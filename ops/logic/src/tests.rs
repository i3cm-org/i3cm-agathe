use super::*;
use std::cell::RefCell;

/// Objects in memory; `query` answers the IDs registered per type and records the filters.
#[derive(Default)]
struct Fake {
    objects: HashMap<String, Value>,
    results: HashMap<String, Vec<String>>,
    queries: RefCell<Vec<(String, String)>>,
    orders: RefCell<Vec<Value>>,
}

impl Host for Fake {
    fn get(&self, id: &str) -> Result<Value, String> {
        self.objects
            .get(id)
            .cloned()
            .ok_or_else(|| error("object.not_found", 404, "not found", "", json!({})))
    }
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        self.queries.borrow_mut().push((
            t.to_string(),
            filter["where"].as_str().unwrap_or_default().to_string(),
        ));
        let ids = self.results.get(t).cloned().unwrap_or_default();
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
    fn ends(&self, id: &str, end: &str, offset: u32, limit: u32) -> Result<Vec<String>, String> {
        let v = self.get(id)?;
        let all: Vec<String> = v["references"][end]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        Ok(all
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect())
    }
    fn order(&self, ops: &Value) -> Result<Value, String> {
        self.orders.borrow_mut().push(ops.clone());
        let mut created = Map::new();
        for op in ops["ops"]
            .as_array()
            .or(ops.as_array())
            .into_iter()
            .flatten()
        {
            if let Some(r) = op["ref"].as_str() {
                created.insert(r.to_string(), json!(format!("id-{r}")));
            }
        }
        Ok(Value::Object(created))
    }
}

fn obj(t: &str, attrs: Value, refs: Value) -> Value {
    json!({ "room": "room-accounting", "created_by": "treasurer", "parts": [{ "type": t, "attributes": attrs }], "references": refs, "_version": 3 })
}

fn club(status: &str) -> Fake {
    let mut f = Fake::default();
    f.objects.insert("run".into(), obj(RUN, json!({ "year": 2026, "postingDate": "2026-02-01", "reminderDate": "2026-01-15", "status": status }), json!({ "receivablesAccount": ["recv"] })));
    f.objects.insert(
        "recv".into(),
        obj("accounting:Account", json!({ "number": "1400" }), json!({})),
    );
    f.objects.insert(
        "rev".into(),
        obj("accounting:Account", json!({ "number": "8000" }), json!({})),
    );
    f.objects
        .insert("fy".into(), obj(YEAR, json!({ "year": 2026 }), json!({})));
    f.objects.insert(
        "adult".into(),
        obj(
            FEE_CLASS,
            json!({ "name": "Adult", "annualFee": { "amount": "60.00", "currency": "EUR" } }),
            json!({ "revenueAccount": ["rev"] }),
        ),
    );
    f.objects.insert(
        "honorary".into(),
        obj(
            FEE_CLASS,
            json!({ "name": "Honorary", "annualFee": { "amount": "0.00", "currency": "EUR" } }),
            json!({ "revenueAccount": ["rev"] }),
        ),
    );
    f.objects.insert(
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
        f.objects.insert(
            member.into(),
            obj(MEMBER, json!({ "memberNumber": number }), json!({})),
        );
        f.objects.insert(
            m.into(),
            obj(
                MEMBERSHIP,
                json!({ "entryDate": "2020-01-01" }),
                json!({ "member": [member], "feeClass": [class] }),
            ),
        );
    }
    f.objects.insert(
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
    f.objects.insert(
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

// --- remind

fn due_runs() -> Fake {
    let mut f = club("planned");
    f.results.insert(RUN.into(), vec!["run".into()]);
    f
}

fn with_task(f: &mut Fake, id: &str) {
    f.objects.get_mut(id).unwrap()["parts"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": TASK, "attributes": { "subject": "x", "status": "open", "role": ROLE } }));
}

#[test]
fn remind_attaches_a_task_with_the_treasurers_role_to_the_run() {
    let f = due_runs();
    let out = remind(&f).unwrap();
    assert_eq!(out["reminded"], json!(["run"]));
    assert_eq!(out["cancelled"], json!([]));
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1);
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
    assert!(q.iter().any(|(t, w)| t == TASK && w == LEGACY_FILTER));
}

#[test]
fn remind_attaches_once_not_twice() {
    let mut f = due_runs();
    with_task(&mut f, "run");
    let out = remind(&f).unwrap();
    assert_eq!(out["reminded"], json!([]));
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn remind_does_nothing_without_due_runs() {
    // future reminder dates and booked runs are left out by the query
    let f = club("planned");
    assert_eq!(remind(&f).unwrap()["reminded"], json!([]));
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn remind_leaves_a_booked_run_alone_even_if_the_query_returns_it() {
    let mut f = club("booked");
    f.results.insert(RUN.into(), vec!["run".into()]);
    assert_eq!(remind(&f).unwrap()["reminded"], json!([]));
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn remind_budget_counts_new_tasks_not_runs_that_carry_one() {
    // more runs that already carry their task than the budget, then one without
    let mut f = club("planned");
    let template = f.objects["run"].clone();
    let mut ids = vec![];
    for i in 0..=REMIND_BUDGET {
        let id = format!("done{i}");
        f.objects.insert(id.clone(), template.clone());
        with_task(&mut f, &id);
        ids.push(id);
    }
    f.objects.insert("late".into(), template);
    ids.push("late".into());
    f.results.insert(RUN.into(), ids);
    assert_eq!(remind(&f).unwrap()["reminded"], json!(["late"]));
}

#[test]
fn remind_stops_at_the_budget() {
    let mut f = club("planned");
    let template = f.objects["run"].clone();
    let ids: Vec<String> = (0..REMIND_BUDGET + 5).map(|i| format!("r{i}")).collect();
    for id in &ids {
        f.objects.insert(id.clone(), template.clone());
    }
    f.results.insert(RUN.into(), ids);
    assert_eq!(
        remind(&f).unwrap()["reminded"].as_array().unwrap().len(),
        REMIND_BUDGET
    );
}

#[test]
fn remind_cancels_open_reminder_tasks_of_earlier_versions() {
    let mut f = due_runs();
    with_task(&mut f, "run");
    let old: Vec<String> = (0..LEGACY_BUDGET + 5).map(|i| format!("old{i}")).collect();
    f.results.insert(TASK.into(), old.clone());
    let out = remind(&f).unwrap();
    assert_eq!(out["reminded"], json!([]));
    assert_eq!(out["cancelled"], json!(old[..LEGACY_BUDGET]));
    let ops = ops_of(&f.orders.borrow()[0]);
    assert_eq!(ops.len(), LEGACY_BUDGET);
    assert_eq!(
        ops[0],
        json!({ "op": "update", "id": "old0", "types": { TASK: { "status": "cancelled" } } })
    );
}

// --- run and the task

#[test]
fn run_detaches_the_task_in_the_booking_order() {
    let mut f = club("planned");
    with_task(&mut f, "run");
    run(&f, &json!({ "id": "run" })).unwrap();
    let orders = f.orders.borrow();
    assert_eq!(orders.len(), 1, "booking and detaching in one order");
    let ops = ops_of(&orders[0]);
    let detach = ops
        .iter()
        .position(|o| o["op"] == "detach")
        .expect("detached");
    assert_eq!(
        ops[detach],
        json!({ "op": "detach", "id": "run", "type": TASK })
    );
    // every end the task may hold is ended before, in the same order
    let ends: Vec<&str> = ops[..detach]
        .iter()
        .filter(|o| o["op"] == "unlink" && o["id"] == "run")
        .map(|o| o["end"].as_str().unwrap())
        .collect();
    assert_eq!(ends, ["assignees", "escalateTo", "editor", "concerns"]);
    assert_eq!(ops.last().unwrap()["types"][RUN]["status"], "booked");
}

#[test]
fn run_without_a_task_detaches_nothing() {
    let f = club("planned");
    run(&f, &json!({ "id": "run" })).unwrap();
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
    f.objects.get_mut("p1").unwrap()["parts"]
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
fn the_booking_text_is_the_runs_if_given() {
    let mut f = club("planned");
    f.objects.get_mut("run").unwrap()["parts"][0]["attributes"]["bookingText"] =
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
    f.objects.insert(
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
    f.objects.get_mut("desk1").unwrap()["references"]["room"] = json!([]);
    let e = run(&f, &json!({ "id": "run" })).unwrap_err();
    assert_eq!(error_id(&e), "agathe.desk_without_room");
    assert!(f.orders.borrow().is_empty());
}
