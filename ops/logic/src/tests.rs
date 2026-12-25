use super::*;
use std::cell::RefCell;

/// Objects in memory; `query` answers the IDs registered per type and records the filters. `order`
/// records every call and applies it to a copy of the objects, which replaces them only when the
/// whole call succeeds. Like the kernel it refuses a changed version (`version.changed`), a second
/// part of a type (`type.already_attached`), a task detached while a link at one of its ends or
/// its deadline facet remains (`reference.type_lost`, `type.precondition`). It refuses attaching or
/// detaching `tasks:Task` on an object of this module by anyone but the module's account
/// (`tasks.part_reserved`), the strictest rule `tasks` has had for it; the module's account passes
/// every version of that rule. `Fake` itself is the caller's
/// handle (a person); `carrier()` and `sys()` give the handle of the module's account `system`,
/// on the same objects. Each call of `order` is recorded with the identity that made it.
/// A facet of another module that requires `tasks:Task`; the module does not know it.
const FOREIGN_FACET: &str = "other:NeedsTask";
/// The facets `tasks` keeps on a task itself and detaches with it, as its own account.
const TASKS_OWN: [&str; 2] = ["tasks:Open", "tasks:Escalation"];

#[derive(Default)]
struct Fake {
    objects: RefCell<HashMap<String, Value>>,
    results: HashMap<String, Vec<String>>,
    queries: RefCell<Vec<(String, String)>>,
    orders: RefCell<Vec<Value>>,
    /// Objects held before anything is written, not counted in `orders`.
    held: RefCell<Vec<String>>,
    /// A run another caller's order books while the hold waits for it.
    booked_meanwhile: Option<&'static str>,
    /// Per call of `order`, who made it: `caller` or `system`.
    by: RefCell<Vec<&'static str>>,
    /// Objects `may` answers `false` for.
    denied: Vec<String>,
    /// Types whose parts the caller cannot read (the kernel leaves them out of `get`).
    unreadable: Vec<&'static str>,
    /// What refers to a deleted object, as the kernel names it to the module's account.
    blockers: Vec<Value>,
    /// `carrier()` fails, as on an operation not marked for the carrier.
    no_carrier: bool,
}

/// The handle of the module's account on a fake.
struct As<'a>(&'a Fake);

impl Fake {
    fn sys(&self) -> As<'_> {
        As(self)
    }
}

impl Host for As<'_> {
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        let hits: Vec<&Value> = self
            .0
            .blockers
            .iter()
            .filter(|b| ids.iter().any(|i| b["target"] == *i))
            .collect();
        Ok(json!({ "blockers": hits, "total": hits.len(), "more_hidden": false }))
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        self.0.get_as("system", id)
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        self.0.query(t, filter)
    }
    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        self.0.may(id, art)
    }
    fn carrier(&self) -> Result<Box<dyn Host + '_>, String> {
        Ok(Box::new(As(self.0)))
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        self.0.order_as("system", ops)
    }
}

fn kernel_error(id: &str, status: u16) -> String {
    json!({ "error_id": id, "status": status }).to_string()
}

impl Host for Fake {
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        self.sys().blockers(ids)
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        self.get_as("caller", id)
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        self.queries.borrow_mut().push((
            t.to_string(),
            filter["where"].as_str().unwrap_or_default().to_string(),
        ));
        let ids = self.results.get(t).cloned().unwrap_or_default();
        // memberships are paged by id with the limit asked for, as the kernel does
        if t == MEMBERSHIP {
            let after = filter["after"].as_str().unwrap_or_default();
            let mut rest: Vec<String> = ids.into_iter().filter(|id| id.as_str() > after).collect();
            let limit = filter["limit"].as_u64().unwrap_or(100) as usize;
            // a full page names where to go on, also when nothing follows
            let more = rest.len() >= limit;
            rest.truncate(limit);
            let next = if more {
                json!(rest.last())
            } else {
                Value::Null
            };
            return Ok(
                json!({ "items": rest.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>(), "next": next }),
            );
        }
        // two pages to exercise paging
        let (page, next) = match filter["after"].as_str() {
            None if ids.len() > 1 => (vec![ids[0].clone()], json!(ids[0])),
            None => (ids, Value::Null),
            Some(_) => (ids[1..].to_vec(), Value::Null),
        };
        Ok(
            json!({ "items": page.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>(), "next": next }),
        )
    }
    fn may(&self, id: &str, _art: &str) -> Result<bool, String> {
        Ok(!self.denied.iter().any(|d| d == id))
    }
    fn carrier(&self) -> Result<Box<dyn Host + '_>, String> {
        if self.no_carrier {
            return Err(kernel_error("module.impersonate_denied", 404));
        }
        Ok(Box::new(self.sys()))
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        self.order_as("caller", ops)
    }
}

impl Fake {
    fn get_as(&self, who: &str, id: &str) -> Result<Value, String> {
        let mut v = self
            .objects
            .borrow()
            .get(id)
            .cloned()
            .ok_or_else(|| error("object.not_found", 404, "not found", "", json!({})))?;
        if who != "system"
            && let Some(parts) = v["parts"].as_array_mut()
        {
            parts.retain(|p| !self.unreadable.iter().any(|t| p["type"] == *t));
        }
        Ok(v)
    }
    fn order_as(&self, who: &'static str, ops: &Value) -> Result<Value, String> {
        if ops[0]["op"] == "hold" {
            let id = ops[0]["id"].as_str().unwrap();
            self.held.borrow_mut().push(id.into());
            if self.booked_meanwhile == Some(id) {
                let mut objects = self.objects.borrow_mut();
                let run = objects.get_mut(id).unwrap();
                run["parts"][0]["attributes"]["status"] = json!("booked");
                run["_version"] = json!(9);
            }
            return Ok(json!({}));
        }
        self.orders.borrow_mut().push(ops.clone());
        self.by.borrow_mut().push(who);
        let mut state = self.objects.borrow().clone();
        for (id, v) in ops["expectVersions"].as_object().into_iter().flatten() {
            if state.get(id).map(|o| &o["_version"]) != Some(v) {
                return Err(kernel_error("version.changed", 409));
            }
        }
        let mut created = Map::new();
        let mut touched = vec![];
        for op in ops["ops"]
            .as_array()
            .or(ops.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(r) = op["ref"].as_str() {
                created.insert(r.to_string(), json!(format!("id-{r}")));
                continue;
            }
            let (Some(id), Some(o)) = (
                op["id"].as_str(),
                op["id"].as_str().and_then(|id| state.get_mut(id)),
            ) else {
                continue;
            };
            let t = op["type"].as_str().unwrap_or_default();
            if op["op"] == "delete" {
                // `tasks` does not check deleting the whole object; the kernel asks `delete` on every
                // type the object carries: the caller (the treasurer) has none on the task types,
                // the module's account none on fee runs
                let denied = if who == "system" {
                    carries(o, RUN)
                } else {
                    carries(o, TASK) || carries(o, DEADLINE)
                };
                if denied {
                    return Err(kernel_error("rights.denied", 403));
                }
                state.remove(id);
                continue;
            }
            match op["op"].as_str().unwrap_or_default() {
                "attach" | "detach" if t == TASK && who != "system" && carries(o, RUN) => {
                    return Err(kernel_error("tasks.part_reserved", 422));
                }
                "attach" => {
                    if carries(o, t) {
                        return Err(kernel_error("type.already_attached", 409));
                    }
                    o["parts"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({ "type": t, "attributes": op["values"].clone() }));
                }
                "detach" => {
                    if t == TASK {
                        if TASK_ENDS.iter().any(|(_, end)| {
                            o["references"][*end]
                                .as_array()
                                .is_some_and(|a| !a.is_empty())
                        }) {
                            return Err(json!({ "error_id": "integrity.violated", "status": 409,
                                "params": { "violations": [{ "error_id": "reference.type_lost" }] } })
                            .to_string());
                        }
                        if carries(o, DEADLINE) || carries(o, FOREIGN_FACET) {
                            return Err(json!({ "error_id": "integrity.violated", "status": 409,
                                "params": { "violations": [{ "error_id": "type.precondition" }] } })
                            .to_string());
                        }
                    }
                    o["parts"].as_array_mut().unwrap().retain(|p| {
                        p["type"] != t && !(t == TASK && TASKS_OWN.iter().any(|o| p["type"] == *o))
                    });
                }
                "unlink" => {
                    if let Some(end) = op["end"].as_str() {
                        let links = o["references"][end].as_array().cloned().unwrap_or_default();
                        o["references"][end] = match op["target"].as_str() {
                            Some(t) => links.into_iter().filter(|l| l != t).collect(),
                            None => json!([]),
                        };
                    }
                }
                "update" => {
                    for (ty, attrs) in op["types"].as_object().into_iter().flatten() {
                        for p in o["parts"].as_array_mut().unwrap() {
                            if p["type"] == *ty {
                                for (k, v) in attrs.as_object().into_iter().flatten() {
                                    p["attributes"][k] = v.clone();
                                }
                            }
                        }
                    }
                }
                _ => continue,
            }
            touched.push(id.to_string());
        }
        for id in touched {
            let o = state.get_mut(&id).unwrap();
            o["_version"] = json!(o["_version"].as_i64().unwrap_or(0) + 1);
        }
        *self.objects.borrow_mut() = state;
        Ok(Value::Object(created))
    }
}

fn obj(t: &str, attrs: Value, refs: Value) -> Value {
    json!({ "room": "room-accounting", "created_by": "treasurer", "parts": [{ "type": t, "attributes": attrs }], "references": refs, "_version": 3 })
}

fn club(status: &str) -> Fake {
    let mut f = Fake::default();
    f.objects.get_mut().insert("run".into(), obj(RUN, json!({ "year": 2026, "postingDate": "2026-02-01", "reminderDate": "2026-01-15", "status": status }), json!({ "receivablesAccount": ["recv"] })));
    f.objects.get_mut().insert(
        "recv".into(),
        obj("accounting:Account", json!({ "number": "1400" }), json!({})),
    );
    f.objects.get_mut().insert(
        "rev".into(),
        obj("accounting:Account", json!({ "number": "8000" }), json!({})),
    );
    f.objects
        .get_mut()
        .insert("fy".into(), obj(YEAR, json!({ "year": 2026 }), json!({})));
    f.objects.get_mut().insert(
        "adult".into(),
        obj(
            FEE_CLASS,
            json!({ "name": "Adult", "annualFee": { "amount": "60.00", "currency": "EUR" } }),
            json!({ "revenueAccount": ["rev"] }),
        ),
    );
    f.objects.get_mut().insert(
        "honorary".into(),
        obj(
            FEE_CLASS,
            json!({ "name": "Honorary", "annualFee": { "amount": "0.00", "currency": "EUR" } }),
            json!({ "revenueAccount": ["rev"] }),
        ),
    );
    f.objects.get_mut().insert(
        "youth".into(),
        obj(
            FEE_CLASS,
            json!({ "name": "Youth", "annualFee": { "amount": "20.00", "currency": "EUR" } }),
            json!({}),
        ),
    );
    for (m, member, number, class) in [
        ("m1", "p1", "M-001", "adult"),
        ("m2", "p2", "M-002", "adult"),
        ("m3", "p3", "M-003", "honorary"),
    ] {
        f.objects.get_mut().insert(
            member.into(),
            obj(MEMBER, json!({ "memberNumber": number }), json!({})),
        );
        f.objects.get_mut().insert(
            m.into(),
            obj(
                MEMBERSHIP,
                json!({ "entryDate": "2020-01-01" }),
                json!({ "member": [member], "feeClass": [class] }),
            ),
        );
    }
    f.objects.get_mut().insert(
        "desk1".into(),
        obj(
            DESK,
            json!({ "name": "Treasurer" }),
            json!({ "clerk": ["treasurer"], "room": ["room-desk"] }),
        ),
    );
    f.results.insert(DESK.into(), vec!["desk1".into()]);
    f.results.insert(YEAR.into(), vec!["fy".into()]);
    f.results.insert(
        MEMBERSHIP.into(),
        vec!["m1".into(), "m2".into(), "m3".into()],
    );
    f
}

fn error_id(e: &str) -> String {
    serde_json::from_str::<Value>(e).unwrap()["error_id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn ops_of(order: &Value) -> Vec<Value> {
    order["ops"]
        .as_array()
        .or(order.as_array())
        .cloned()
        .unwrap_or_default()
}

// --- run

#[test]
fn run_books_one_balanced_draft_per_paying_membership_in_one_order() {
    let f = club("planned");
    let out = run(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(out["booked"], 2);
    assert_eq!(out["skipped"], 1);
    assert_eq!(out["entries"], json!(["id-e0", "id-e1"]));
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1, "everything in one order");
    assert_eq!(orders[0]["expectVersions"]["run"], 3);
    let ops = ops_of(&orders[0]);
    let entries: Vec<&Value> = ops
        .iter()
        .filter(|o| o["op"] == "create" && o["types"][ENTRY].is_object())
        .collect();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0]["types"][ENTRY]["status"], "draft");
    assert_eq!(
        entries[0]["types"][ENTRY]["documentNumber"],
        "FEE-2026-M-001"
    );
    assert_eq!(entries[0]["room"], "room-desk");
    let lines: Vec<&Value> = ops
        .iter()
        .filter(|o| o["op"] == "create" && o["types"][LINE].is_object())
        .collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0]["types"][LINE]["side"], "debit");
    assert_eq!(lines[1]["types"][LINE]["side"], "credit");
    assert_eq!(
        lines[0]["types"][LINE]["amount"],
        lines[1]["types"][LINE]["amount"]
    );
    let accounts: Vec<&str> = ops
        .iter()
        .filter(|o| o["reference"] == "accounting:JournalLine.account")
        .map(|o| o["to"].as_str().unwrap())
        .collect();
    assert_eq!(accounts, ["recv", "rev", "recv", "rev"]);
    assert!(
        ops.iter()
            .any(|o| o["reference"] == "accounting:JournalEntry.fiscalYear" && o["to"] == "fy")
    );
    assert_eq!(
        ops.iter()
            .filter(|o| o["reference"] == "agathe:FeeRun.entries")
            .count(),
        2
    );
    assert_eq!(ops.last().unwrap()["types"][RUN]["status"], "booked");
}

#[test]
fn run_selects_memberships_active_in_the_year() {
    let f = club("planned");
    run(&f, &json!({ "id": "run" })).unwrap();
    let q = f.queries.borrow();
    let (_, filter) = q.iter().find(|(t, _)| t == MEMBERSHIP).unwrap();
    assert_eq!(
        filter,
        "entryDate <= '2026-12-31' and (exitDate.empty() or exitDate >= '2026-01-01')"
    );
    assert!(q.iter().any(|(t, w)| t == YEAR && w == "year = 2026"));
}

#[test]
fn run_stops_before_writing_when_a_fee_class_has_no_revenue_account() {
    let mut f = club("planned");
    f.objects.get_mut().insert(
        "m4".into(),
        obj(
            MEMBERSHIP,
            json!({}),
            json!({ "member": ["p1"], "feeClass": ["youth"] }),
        ),
    );
    f.results.get_mut(MEMBERSHIP).unwrap().push("m4".into());
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.no_revenue_account");
    assert!(
        e.contains("\"feeClass\":\"youth\"") && e.contains("Youth"),
        "{e}"
    );
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn run_refuses_a_booked_run_and_a_missing_fiscal_year() {
    let f = club("booked");
    assert_eq!(
        error_id(&run(&f, &json!({ "id": "run" })).unwrap_err()),
        "agathe.already_booked"
    );
    let mut f = club("planned");
    f.results.remove(YEAR);
    assert_eq!(
        error_id(&run(&f, &json!({ "id": "run" })).unwrap_err()),
        "agathe.no_fiscal_year"
    );
    assert!(f.orders.borrow().is_empty());
    assert_eq!(
        error_id(&run(&f, &json!({ "id": "adult" })).unwrap_err()),
        "agathe.not_a_fee_run"
    );
    assert_eq!(
        error_id(&run(&f, &json!({})).unwrap_err()),
        "agathe.missing_id"
    );
}

#[test]
fn zero_fees_are_recognized() {
    assert!(is_zero(&json!({ "amount": "0.00" })));
    assert!(is_zero(&json!({ "amount": "-0" })));
    assert!(!is_zero(&json!({ "amount": "0.01" })));
    assert!(!is_zero(&json!({ "amount": "10" })));
}

// --- run in portions

/// A club with `n` paying memberships.
fn big_club(n: usize) -> Fake {
    let mut f = club("planned");
    let template = f.objects.borrow()["m1"].clone();
    let ids: Vec<String> = (0..n).map(|i| format!("b{i:04}")).collect();
    for id in &ids {
        f.objects.get_mut().insert(id.clone(), template.clone());
    }
    f.results.insert(MEMBERSHIP.into(), ids);
    f
}

fn check(f: &Fake) -> Result<Value, String> {
    let changed = json!([{ "id": "run", "kinds": ["update"], "deleted": false }]);
    check_run(f, &json!({ "phase": "transaction", "changed": changed }))
}

#[test]
fn a_run_in_portions_books_every_membership_once_and_is_booked_last() {
    // the last portion is a part of one, or empty after a full one
    for rest in [5, 0] {
        let mut f = big_club(2 * PORTION + rest);
        with_task(&mut f, "run");
        let call = json!({ "id": "run", "portion": true });
        for _ in 0..2 {
            let out = run(&f, &call).unwrap();
            assert_eq!(
                (&out["done"], &out["booked"]),
                (&json!(false), &json!(PORTION))
            );
            let view = f.get("run").unwrap();
            assert_eq!(part(&view, RUN).unwrap()["status"], "planned");
            assert!(carries(&view, TASK), "the task ends with the last portion");
            assert_eq!(error_id(&check(&f).unwrap_err()), "agathe.run_incomplete");
        }
        // the last call: the run is begun, so it goes on in portions without the parameter
        let out = run(&f, &json!({ "id": "run" })).unwrap();
        assert_eq!((&out["done"], &out["booked"]), (&json!(true), &json!(rest)));
        let view = f.get("run").unwrap();
        assert_eq!(part(&view, RUN).unwrap()["status"], "booked");
        assert!(part(&view, RUN).unwrap()["bookedUpTo"].is_null());
        assert!(!carries(&view, TASK));
        check(&f).unwrap();
        // what each call expects; the first version given for an object counts, at the end
        for (i, order) in f.orders.borrow().iter().take(2).enumerate() {
            assert_eq!(order["expectVersions"]["adult"], 3);
            assert!(i > 0 || order["expectVersions"]["run"] == 3);
        }
        // one entry per membership over all calls
        let entries: usize = f
            .orders
            .borrow()
            .iter()
            .flat_map(ops_of)
            .filter(|o| o["reference"] == "agathe:FeeRun.entries")
            .count();
        assert_eq!(entries, 2 * PORTION + rest);
        assert_eq!(
            error_id(&run(&f, &call).unwrap_err()),
            "agathe.already_booked"
        );
    }
}

#[test]
fn a_run_booked_by_another_caller_meanwhile_is_not_booked_again() {
    for call in [
        json!({ "id": "run" }),
        json!({ "id": "run", "portion": true }),
    ] {
        let mut f = club("planned");
        f.booked_meanwhile = Some("run");
        assert_eq!(
            error_id(&run(&f, &call).unwrap_err()),
            "agathe.already_booked"
        );
        assert_eq!(*f.held.borrow(), ["run"]);
        assert!(f.orders.borrow().is_empty());
    }
}

#[test]
fn without_portion_a_large_run_is_one_order() {
    let f = big_club(PORTION + 1);
    let out = run(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(
        (&out["done"], &out["booked"]),
        (&json!(true), &json!(PORTION + 1))
    );
    assert_eq!(f.orders.borrow().len(), 1);
}

#[test]
fn a_run_in_portions_without_memberships_is_booked() {
    let mut f = club("planned");
    f.results.remove(MEMBERSHIP);
    let out = run(&f, &json!({ "id": "run", "portion": true })).unwrap();
    assert_eq!((&out["done"], &out["booked"]), (&json!(true), &json!(0)));
    assert_eq!(
        part(&f.get("run").unwrap(), RUN).unwrap()["status"],
        "booked"
    );
}

#[test]
fn check_run_leaves_out_deleted_runs_and_refuses_unreadable_ones() {
    let f = Fake::default();
    let of = |deleted: bool| json!({ "phase": "transaction", "changed": [{ "id": "x", "kinds": ["update"], "deleted": deleted }] });
    check_run(&f, &of(true)).unwrap();
    assert_eq!(
        error_id(&check_run(&f, &of(false)).unwrap_err()),
        "agathe.not_checkable"
    );
    assert_eq!(
        error_id(&check_run(&f, &json!({ "id": "x" })).unwrap_err()),
        "agathe.hook_only"
    );
}

// --- remind

fn due_runs() -> Fake {
    let mut f = club("planned");
    f.results.insert(RUN.into(), vec!["run".into()]);
    f
}

fn with_task(f: &mut Fake, id: &str) {
    f.objects.get_mut().get_mut(id).unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": TASK, "attributes": { "subject": "x", "status": "open", "role": ROLE } }));
}

#[test]
fn remind_attaches_a_task_with_the_treasurers_role_to_the_run() {
    let f = due_runs();
    let out = remind(&f.sys()).unwrap();
    assert_eq!(out["reminded"], json!(["run"]));
    assert_eq!(out["legacyDeferred"], true);
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1);
    assert_eq!(orders[0]["expectVersions"], json!({ "run": 3 }));
    let ops = ops_of(&orders[0]);
    assert_eq!(
        ops,
        vec![
            json!({ "op": "attach", "id": "run", "type": TASK, "values": {
            "subject": "Fee run 2026 is due for booking", "status": "open",
            "role": "agathe:treasurer", "dueDate": "2026-02-01" } })
        ]
    );
    // no task object of its own, no assignees, no concerns
    assert!(ops.iter().all(|o| o["op"] == "attach"));
    let q = f.queries.borrow();
    assert!(q.iter().any(|(t, w)| t == RUN
        && w == "status = 'planned' and reminderDate <= today() and _frozen = false"));
    // old tasks wait for a day without anything to attach
    assert!(!q.iter().any(|(t, _)| t == TASK));
    assert!(carries(&f.get("run").unwrap(), TASK));
}

#[test]
fn remind_attaches_once_not_twice() {
    let f = due_runs();
    assert_eq!(remind(&f.sys()).unwrap()["reminded"], json!(["run"]));
    assert_eq!(remind(&f.sys()).unwrap()["reminded"], json!([]));
    assert_eq!(f.orders.borrow().len(), 1, "no second attach");
    // and the kernel would refuse one
    let e = f
        .sys()
        .order(&json!([{ "op": "attach", "id": "run", "type": TASK, "values": {} }]))
        .unwrap_err();
    assert_eq!(error_id(&e), "type.already_attached");
}

/// Changes the run's version after it was read, as a concurrent order would.
struct Racing(Fake);

impl Host for Racing {
    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        self.0.blockers(ids)
    }
    fn get(&self, id: &str) -> Result<Value, String> {
        let v = self.0.get(id)?;
        if let Some(o) = self.0.objects.borrow_mut().get_mut(id) {
            o["_version"] = json!(99);
        }
        Ok(v)
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        self.0.query(t, filter)
    }
    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        self.0.may(id, art)
    }
    fn carrier(&self) -> Result<Box<dyn Host + '_>, String> {
        self.0.carrier()
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        // a schedule runs as the module's account
        self.0.sys().order(ops)
    }
}

#[test]
fn remind_attaches_nothing_to_a_run_changed_meanwhile() {
    let f = Racing(due_runs());
    let e = remind(&f).unwrap_err();
    assert_eq!(error_id(&e), "version.changed");
    assert!(!carries(&f.0.get("run").unwrap(), TASK));
}

#[test]
fn remind_does_nothing_without_due_runs() {
    // future reminder dates and booked runs are left out by the query
    let f = club("planned");
    assert_eq!(remind(&f.sys()).unwrap()["reminded"], json!([]));
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn remind_leaves_a_booked_run_alone_even_if_the_query_returns_it() {
    let mut f = club("booked");
    f.results.insert(RUN.into(), vec!["run".into()]);
    assert_eq!(remind(&f.sys()).unwrap()["reminded"], json!([]));
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn remind_budget_counts_new_tasks_not_runs_that_carry_one() {
    // more runs that already carry their task than the budget, then one without
    let mut f = club("planned");
    let template = f.objects.borrow()["run"].clone();
    let mut ids = vec![];
    for i in 0..=REMIND_BUDGET {
        let id = format!("done{i}");
        f.objects.get_mut().insert(id.clone(), template.clone());
        with_task(&mut f, &id);
        ids.push(id);
    }
    f.objects.get_mut().insert("late".into(), template);
    ids.push("late".into());
    f.results.insert(RUN.into(), ids);
    assert_eq!(remind(&f.sys()).unwrap()["reminded"], json!(["late"]));
}

#[test]
fn remind_stops_at_the_budget() {
    let mut f = club("planned");
    let template = f.objects.borrow()["run"].clone();
    let ids: Vec<String> = (0..REMIND_BUDGET + 5).map(|i| format!("r{i}")).collect();
    for id in &ids {
        f.objects.get_mut().insert(id.clone(), template.clone());
    }
    f.results.insert(RUN.into(), ids);
    assert_eq!(
        remind(&f.sys()).unwrap()["reminded"]
            .as_array()
            .unwrap()
            .len(),
        REMIND_BUDGET
    );
}

#[test]
fn remind_cancels_old_reminder_tasks_on_a_day_without_attaches() {
    let mut f = due_runs();
    with_task(&mut f, "run");
    let old: Vec<String> = (0..LEGACY_BUDGET + 5).map(|i| format!("old{i}")).collect();
    f.results.insert(TASK.into(), old.clone());
    f.denied = vec!["old1".into()];
    let out = remind(&f.sys()).unwrap();
    assert_eq!(out["reminded"], json!([]));
    let cancelled: Vec<&String> = old[..=LEGACY_BUDGET]
        .iter()
        .filter(|t| *t != "old1")
        .collect();
    assert_eq!(out["cancelled"], json!(cancelled));
    assert_eq!(out["skipped"], json!(["old1"]));
    assert!(
        f.queries
            .borrow()
            .iter()
            .any(|(t, w)| t == TASK && w == LEGACY_FILTER)
    );
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1);
    let ops = ops_of(&orders[0]);
    assert_eq!(ops.len(), LEGACY_BUDGET);
    assert_eq!(
        ops[0],
        json!({ "op": "update", "id": "old0", "types": { TASK: { "status": "cancelled" } } })
    );
}

#[test]
fn old_tasks_it_may_not_write_do_not_take_the_budget() {
    let mut f = club("planned");
    let old: Vec<String> = (0..LEGACY_BUDGET * 2).map(|i| format!("old{i}")).collect();
    f.results.insert(TASK.into(), old.clone());
    // the first budget's worth cannot be written
    f.denied = old[..LEGACY_BUDGET].to_vec();
    let out = remind(&f.sys()).unwrap();
    assert_eq!(out["skipped"], json!(old[..LEGACY_BUDGET]));
    assert_eq!(out["cancelled"], json!(old[LEGACY_BUDGET..]));
    assert_eq!(ops_of(&f.orders.borrow()[0]).len(), LEGACY_BUDGET);
}

#[test]
fn remind_leaves_old_tasks_for_later_when_it_attaches() {
    let mut f = due_runs();
    f.results.insert(TASK.into(), vec!["old0".into()]);
    let out = remind(&f.sys()).unwrap();
    assert_eq!(out["reminded"], json!(["run"]));
    assert_eq!(out["cancelled"], json!([]));
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1);
    assert!(ops_of(&orders[0]).iter().all(|o| o["op"] == "attach"));
}

// --- run and the task

#[test]
fn run_books_as_the_caller_and_ends_the_task_as_the_modules_account() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    // links the module never makes
    f.objects.get_mut().get_mut("run").unwrap()["references"]["assignees"] = json!(["someone"]);
    f.objects.get_mut().get_mut("run").unwrap()["references"]["occurrences"] = json!(["t2"]);
    run(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(*f.by.borrow(), ["caller", "system"]);
    let orders = f.orders.borrow();
    // the booking: in the caller's identity, with the run's version, nothing of the task
    let booking = ops_of(&orders[0]);
    assert_eq!(orders[0]["expectVersions"]["run"], 3);
    assert!(
        booking
            .iter()
            .all(|o| o["op"] != "detach" && o["op"] != "unlink")
    );
    assert_eq!(booking.last().unwrap()["types"][RUN]["status"], "booked");
    // the task: as the module's account, its links first, then the part
    let cleanup = ops_of(&orders[1]);
    let ends: Vec<&str> = cleanup
        .iter()
        .filter(|o| o["op"] == "unlink" && o["id"] == "run")
        .map(|o| o["end"].as_str().unwrap())
        .collect();
    assert_eq!(
        ends,
        [
            "assignees",
            "escalateTo",
            "editor",
            "concerns",
            "series",
            "occurrences",
            "current",
            "currentOf"
        ]
    );
    assert_eq!(
        cleanup.last().unwrap(),
        &json!({ "op": "detach", "id": "run", "type": TASK })
    );
    let after = f.get("run").unwrap();
    assert!(!carries(&after, TASK));
    assert_eq!(part(&after, RUN).unwrap()["status"], "booked");
}

#[test]
fn run_detaches_a_deadline_before_the_task() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.objects.get_mut().get_mut("run").unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": DEADLINE, "attributes": { "direction": "against_us" } }));
    run(&f, &json!({ "id": "run" })).unwrap();
    let ops = ops_of(&f.orders.borrow()[1]);
    let detached: Vec<&str> = ops
        .iter()
        .filter(|o| o["op"] == "detach")
        .map(|o| o["type"].as_str().unwrap())
        .collect();
    assert_eq!(detached, [DEADLINE, TASK]);
    let after = f.get("run").unwrap();
    assert!(!carries(&after, TASK) && !carries(&after, DEADLINE));
}

#[test]
fn an_escalated_task_ends_with_the_booking_and_with_cancel() {
    for cancelled in [false, true] {
        let mut f = club("planned");
        with_task(&mut f, "run");
        for t in TASKS_OWN {
            f.objects.get_mut().get_mut("run").unwrap()["parts"]
                .as_array_mut()
                .unwrap()
                .push(json!({ "type": t, "attributes": {} }));
        }
        if cancelled {
            cancel(&f, &json!({ "id": "run" })).unwrap();
            assert!(f.get("run").is_err());
        } else {
            run(&f, &json!({ "id": "run" })).unwrap();
            let after = f.sys().get("run").unwrap();
            assert!(
                [TASK, TASKS_OWN[0], TASKS_OWN[1]]
                    .iter()
                    .all(|t| !carries(&after, t))
            );
        }
        // `tasks` detaches its own facets: the module's account has no rights on them
        assert!(
            f.orders
                .borrow()
                .iter()
                .flat_map(ops_of)
                .all(|o| TASKS_OWN.iter().all(|t| o["type"] != *t))
        );
    }
}

#[test]
fn run_ends_the_task_also_when_the_caller_cannot_read_it() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.unreadable = vec![TASK, DEADLINE];
    assert!(
        !carries(&f.get("run").unwrap(), TASK),
        "hidden from the caller"
    );
    run(&f, &json!({ "id": "run" })).unwrap();
    assert!(!carries(&f.sys().get("run").unwrap(), TASK));
}

#[test]
fn the_fake_refuses_the_task_part_to_a_person_like_tasks() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    for op in ["detach", "attach"] {
        let e = f
            .order(&json!([{ "op": op, "id": "run", "type": TASK, "values": {} }]))
            .unwrap_err();
        assert_eq!(error_id(&e), "tasks.part_reserved");
    }
}

#[test]
fn run_fails_as_a_whole_when_the_task_cannot_be_ended() {
    // a failed call aborts the kernel's whole order, the booking included: `run` passes the
    // failure on instead of answering success
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.no_carrier = true;
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "module.impersonate_denied");
}

#[test]
fn the_fake_refuses_a_detach_like_the_kernel() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.objects.get_mut().get_mut("run").unwrap()["references"]["escalateTo"] = json!(["boss"]);
    let e = f
        .sys()
        .order(&json!([{ "op": "detach", "id": "run", "type": TASK }]))
        .unwrap_err();
    assert!(e.contains("reference.type_lost"), "{e}");
    assert!(carries(&f.get("run").unwrap(), TASK), "nothing applied");
}

#[test]
fn run_without_a_task_detaches_nothing() {
    let f = club("planned");
    run(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(*f.by.borrow(), ["caller"]);
    let ops = ops_of(&f.orders.borrow()[0]);
    assert!(
        ops.iter()
            .all(|o| o["op"] != "detach" && o["op"] != "unlink")
    );
}

#[test]
fn run_sets_due_date_period_and_debtor_for_billing() {
    let mut f = club("planned");
    // p1 carries billing data, p2 does not
    f.objects.get_mut().get_mut("p1").unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": DEBTOR, "attributes": { "country": "DE" } }));
    run(&f, &json!({ "id": "run" })).unwrap();
    let orders = f.orders.borrow();
    let ops = ops_of(&orders[0]);
    let entry = &ops.iter().find(|o| o["ref"] == "e0").unwrap()["types"][ENTRY];
    assert_eq!(entry["dueDate"], "2026-02-01");
    assert_eq!(entry["serviceStart"], "2026-01-01");
    assert_eq!(entry["serviceEnd"], "2026-12-31");
    let debtors: Vec<(&str, &str)> = ops
        .iter()
        .filter(|o| o["reference"] == "accounting:JournalEntry.debtor")
        .map(|o| (o["from"].as_str().unwrap(), o["to"].as_str().unwrap()))
        .collect();
    assert_eq!(debtors, [("e0", "p1")]);
    drop(orders);
    // one of the two booked memberships has no billing data
    let f2 = club("planned");
    assert_eq!(
        run(&f2, &json!({ "id": "run" })).unwrap()["withoutDebtor"],
        2
    );
}

#[test]
fn a_run_with_invoices_marks_its_drafts_and_names_missing_billing_data() {
    let mut f = club("planned");
    f.objects.get_mut().get_mut("run").unwrap()["parts"][0]["attributes"]["withInvoices"] =
        json!(true);
    f.objects.get_mut().get_mut("p1").unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": DEBTOR, "attributes": { "country": "DE" } }));
    let answer = run(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(answer["withoutDebtor"], 1);
    assert_eq!(
        answer["missingDebtor"],
        json!([{ "entry": "id-e1", "memberNumber": "M-002" }])
    );
    let ops = ops_of(&f.orders.borrow()[0]);
    let states: Vec<&Value> = ops
        .iter()
        .filter_map(|o| o["types"].get(ENTRY))
        .map(|e| &e["invoiceState"])
        .collect();
    assert!(
        ops.iter()
            .any(|o| o["reference"] == "accounting:JournalEntry.debtor" && o["from"] == "e0"),
        "billing data are linked as without invoices"
    );
    // also the one without billing data: no fee is finalized without its invoice unnoticed
    assert_eq!(states, ["pending", "pending"]);
}

#[test]
fn a_run_without_invoices_leaves_its_drafts_unmarked() {
    for flag in [Value::Null, json!(false)] {
        let mut f = club("planned");
        f.objects.get_mut().get_mut("run").unwrap()["parts"][0]["attributes"]["withInvoices"] =
            flag;
        let answer = run(&f, &json!({ "id": "run" })).unwrap();
        assert!(answer.get("missingDebtor").is_none());
        assert!(
            ops_of(&f.orders.borrow()[0])
                .iter()
                .filter_map(|o| o["types"].get(ENTRY))
                .all(|e| e.get("invoiceState").is_none())
        );
    }
}

#[test]
fn portions_with_invoices_name_missing_billing_data_per_call() {
    let mut f = big_club(PORTION + 2);
    f.objects.get_mut().get_mut("run").unwrap()["parts"][0]["attributes"]["withInvoices"] =
        json!(true);
    let named = |v: &Value| {
        let missing = v["missingDebtor"].as_array().unwrap();
        let booked = v["entries"].as_array().unwrap();
        assert!(missing.iter().all(|m| booked.contains(&m["entry"])));
        missing.len()
    };
    let first = run(&f, &json!({ "id": "run", "portion": true })).unwrap();
    let last = run(&f, &json!({ "id": "run", "portion": true })).unwrap();
    assert_eq!((named(&first), named(&last)), (PORTION, 2));
}

#[test]
fn the_booking_text_is_the_runs_if_given() {
    let mut f = club("planned");
    f.objects.get_mut().get_mut("run").unwrap()["parts"][0]["attributes"]["bookingText"] =
        json!("Mitgliedsbeitrag");
    run(&f, &json!({ "id": "run" })).unwrap();
    let ops = ops_of(&f.orders.borrow()[0]);
    assert_eq!(
        ops.iter().find(|o| o["ref"] == "e0").unwrap()["types"][ENTRY]["text"],
        "Mitgliedsbeitrag 2026 M-001"
    );
}

// --- desks

#[test]
fn run_books_in_the_room_of_the_one_desk_the_caller_reads() {
    let f = club("planned");
    run(&f, &json!({ "id": "run" })).unwrap();
    let ops = ops_of(&f.orders.borrow()[0]);
    let creates: Vec<&Value> = ops.iter().filter(|o| o["op"] == "create").collect();
    assert_eq!(creates.len(), 6, "two entries with two lines each");
    assert!(creates.iter().all(|o| o["room"] == "room-desk"));
    // desks are looked up among those the caller reads, without a filter
    assert!(
        f.queries
            .borrow()
            .iter()
            .any(|(t, w)| t == DESK && w.is_empty())
    );
}

#[test]
fn run_without_a_desk_refuses_before_writing() {
    let mut f = club("planned");
    f.results.remove(DESK);
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.no_desk");
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn run_with_several_desks_names_them_unless_one_is_given() {
    let mut f = club("planned");
    f.objects.get_mut().insert(
        "desk2".into(),
        obj(
            DESK,
            json!({ "name": "Second" }),
            json!({ "room": ["room-desk2"] }),
        ),
    );
    f.results
        .insert(DESK.into(), vec!["desk1".into(), "desk2".into()]);
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.desk_ambiguous");
    let v: Value = serde_json::from_str(&e).unwrap();
    assert_eq!(
        v["params"]["desks"],
        json!([{ "id": "desk1", "name": "Treasurer" }, { "id": "desk2", "name": "Second" }])
    );
    assert!(f.orders.borrow().is_empty());
    // with the desk given, its room
    run(&f, &json!({ "id": "run", "desk": "desk2" })).unwrap();
    let ops = ops_of(&f.orders.borrow()[0]);
    assert!(
        ops.iter()
            .filter(|o| o["op"] == "create")
            .all(|o| o["room"] == "room-desk2")
    );
}

#[test]
fn run_refuses_a_desk_that_is_none_or_has_no_room() {
    let mut f = club("planned");
    let e = run(&f, &json!({ "id": "run", "desk": "recv" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.not_a_desk");
    let e = run(&f, &json!({ "id": "run", "desk": "nowhere" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.not_a_desk");
    f.objects.get_mut().get_mut("desk1").unwrap()["references"]["room"] = json!([]);
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.desk_without_room");
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn run_fails_when_the_accounts_order_is_refused() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.objects.get_mut().get_mut("run").unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": FOREIGN_FACET, "attributes": {} }));
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert!(e.contains("type.precondition"), "{e}");
    assert_eq!(*f.by.borrow(), ["caller", "system"]);
}

#[test]
fn cancel_ends_the_task_as_the_modules_account_and_deletes_as_the_caller() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    f.objects.get_mut().get_mut("run").unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": DEADLINE, "attributes": {} }));
    let out = cancel(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(out["taskEnded"], true);
    assert_eq!(*f.by.borrow(), ["system", "caller"]);
    let orders = f.orders.borrow();
    assert_eq!(orders[0]["expectVersions"]["run"], 3);
    assert_eq!(
        ops_of(&orders[0]).last().unwrap(),
        &json!({ "op": "detach", "id": "run", "type": TASK })
    );
    assert_eq!(orders[1], json!([{ "op": "delete", "id": "run" }]));
    assert!(f.get("run").is_err());
}

#[test]
fn cancel_without_a_task_only_deletes() {
    let f = club("planned");
    let out = cancel(&f, &json!({ "id": "run" })).unwrap();
    assert_eq!(out["taskEnded"], false);
    assert_eq!(*f.by.borrow(), ["caller"]);
    let orders = f.orders.borrow();
    assert_eq!(orders[0]["expectVersions"]["run"], 3);
    assert_eq!(ops_of(&orders[0]), [json!({ "op": "delete", "id": "run" })]);
    assert!(f.get("run").is_err());
}

#[test]
fn cancel_refuses_a_booked_run() {
    let mut f = club("booked");
    with_task(&mut f, "run");
    let e = cancel(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.already_booked");
    assert!(f.orders.borrow().is_empty());
    assert_eq!(
        error_id(&cancel(&f, &json!({})).unwrap_err()),
        "agathe.missing_id"
    );
}

#[test]
fn the_fake_refuses_deleting_a_run_with_its_task_without_delete_on_every_type() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    let e = f
        .order(&json!([{ "op": "delete", "id": "run" }]))
        .unwrap_err();
    assert_eq!(error_id(&e), "rights.denied");
}

fn delete_hook(f: &Fake) -> Result<Value, String> {
    guard_run(
        f,
        &json!({ "phase": "before", "on": "delete", "type": RUN, "id": "run", "op": { "op": "delete", "id": "run" } }),
    )
}

#[test]
fn a_booked_run_is_not_deleted_whatever_the_caller_reads() {
    let mut f = club("booked");
    assert_eq!(
        error_id(&delete_hook(&f).unwrap_err()),
        "agathe.booked_run_stays"
    );
    f.unreadable.push(RUN);
    assert_eq!(
        error_id(&delete_hook(&f).unwrap_err()),
        "agathe.booked_run_stays"
    );
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn a_planned_run_is_deleted() {
    delete_hook(&club("planned")).unwrap();
}

fn update_hook(f: &Fake, values: Value) -> Result<Value, String> {
    guard_run(
        f,
        &json!({ "phase": "before", "on": "update", "type": RUN, "id": "run",
            "op": { "op": "update", "id": "run", "types": { RUN: values } } }),
    )
}

#[test]
fn a_booked_run_is_not_set_back() {
    let f = club("booked");
    for status in [json!("planned"), Value::Null] {
        assert_eq!(
            error_id(&update_hook(&f, json!({ "status": status })).unwrap_err()),
            "agathe.booked_run_stays"
        );
    }
    update_hook(&f, json!({ "bookingText": "Fee" })).unwrap();
    update_hook(&f, json!({ "status": "booked" })).unwrap();
}

#[test]
fn a_planned_run_is_changed_and_booked() {
    let f = club("planned");
    update_hook(&f, json!({ "status": "planned", "year": 2027 })).unwrap();
    update_hook(&f, json!({ "status": "booked" })).unwrap();
}

#[test]
fn a_run_nobody_reads_is_not_let_through() {
    let f = Fake::default();
    assert_eq!(error_id(&delete_hook(&f).unwrap_err()), "object.not_found");
}

#[test]
fn guard_run_refuses_a_direct_call() {
    let e = guard_run(&club("planned"), &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.hook_only");
}

#[test]
fn a_cloned_run_is_planned_and_a_new_one_is_left_alone() {
    let f = club("planned");
    f.objects.borrow_mut().get_mut("run").unwrap()["parts"][0]["attributes"]
        .as_object_mut()
        .unwrap()
        .remove("status");
    plan_clone(&f, &json!({ "id": "run", "phase": "after" })).unwrap();
    assert!(f.orders.borrow().is_empty(), "created, not cloned");
    plan_clone(
        &f,
        &json!({ "id": "run", "phase": "after", "clonedFrom": "old" }),
    )
    .unwrap();
    assert_eq!(
        f.objects.borrow()["run"]["parts"][0]["attributes"]["status"],
        "planned"
    );
    assert_eq!(*f.by.borrow(), ["system"]);
    assert_eq!(
        error_id(&plan_clone(&f, &json!({ "id": "run", "clonedFrom": "old" })).unwrap_err()),
        "agathe.hook_only"
    );
}

#[test]
fn a_deleted_draft_leaves_its_run_as_the_modules_account() {
    let mut f = club("booked");
    f.objects.get_mut().get_mut("run").unwrap()["references"]["entries"] = json!(["e1", "e2"]);
    f.blockers = vec![
        json!({ "object": "run", "type": RUN, "field": "entries", "target": "e2" }),
        json!({ "object": "run", "type": RUN, "field": "entries", "target": "e1" }),
        json!({ "object": "x", "type": "other:Thing", "field": "entry", "target": "e1" }),
    ];
    release_entry(&f, &json!({ "id": "e1", "phase": "after" })).unwrap();
    assert_eq!(
        f.objects.borrow()["run"]["references"]["entries"],
        json!(["e2"])
    );
    assert_eq!(*f.by.borrow(), ["system"]);
    // an entry of no run: nothing to do
    release_entry(&f, &json!({ "id": "e9", "phase": "after" })).unwrap();
    assert_eq!(f.orders.borrow().len(), 1);
}
