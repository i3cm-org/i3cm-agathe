//! Operations of the agathe module, written against a small `Host` trait so that they can be
//! tested without the kernel. The component (`agathe-ops`) implements `Host` on the kernel's
//! connection.
//!
//! A fee run books the annual fee of every membership active in its year as a draft journal entry
//! (debit receivables, credit the revenue account of the fee class), all in one order or in portions
//! within one explicit transaction of the caller, in the room of the caller's accounting desk. The
//! schedule `remind` attaches the part type `tasks:Task` to each planned fee run whose reminder date has come, with the treasurer's role; booking the run,
//! or cancelling it (`cancel`), detaches it again.

use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub const RUN: &str = "agathe:FeeRun";
pub const POSTING: &str = "agathe:FeeClassPosting";
pub const MEMBERSHIP: &str = "members:Membership";
pub const MEMBER: &str = "members:Member";
pub const FEE_CLASS: &str = "members:FeeClass";
pub const ENTRY: &str = "accounting:JournalEntry";
pub const LINE: &str = "accounting:JournalLine";
pub const YEAR: &str = "accounting:FiscalYear";
pub const DEBTOR: &str = "accounting:Debtor";
pub const DESK: &str = "accounting:Desk";
pub const TASK: &str = "tasks:Task";
pub const DEADLINE: &str = "tasks:Deadline";

/// The responsible role of a due fee run: the profile name of the treasurer.
pub const ROLE: &str = "agathe:treasurer";

/// Most memberships one call of `run` books when it books a run in portions.
/// Well below what one call manages within the kernel's 10 seconds.
pub const PORTION: usize = 25;

/// `origin` of the separate reminder tasks that versions before 0.5.0 created; `remind` cancels
/// those still open.
pub const REMIND_ORIGIN: &str = "agathe:remind";

/// Most fee runs one run of `remind` attaches a task to; the rest follows the next day.
pub const REMIND_BUDGET: usize = 100;

/// Most due fee runs one run of `remind` looks at (runs that already carry a task included).
pub const REMIND_SCAN: usize = 10_000;

/// Most old reminder tasks one run of `remind` cancels; the rest follows the next day.
pub const LEGACY_BUDGET: usize = 100;

/// Most open old reminder tasks one run of `remind` looks at, those it may not write included, so
/// that they do not take the place of others for good.
pub const LEGACY_SCAN: usize = 1_000;

/// Open old reminder tasks, which `remind` cancels.
pub const LEGACY_FILTER: &str =
    "origin = 'agathe:remind' and status != 'done' and status != 'cancelled' and _frozen = false";

/// Ends of `tasks:Task` at which the task part of a fee run may be linked (`reference`, `end`):
/// those it holds and those of other tasks that point to it. The kernel refuses to detach a type
/// while a reference that needs it is still linked, so `run` ends them first, also links the
/// module never makes. `parent` and `subtasks` are left out: `tasks` (0.7.0-alpha.5 and later)
/// refuses them for a task with a role.
pub const TASK_ENDS: [(&str, &str); 8] = [
    ("tasks:Task.assignees", "assignees"),
    ("tasks:Task.escalateTo", "escalateTo"),
    ("tasks:Task.editor", "editor"),
    ("tasks:Task.concerns", "concerns"),
    ("tasks:Task.series", "series"),
    ("tasks:Task.series", "occurrences"),
    ("tasks:Task.current", "current"),
    ("tasks:Task.current", "currentOf"),
];

/// What the operations need from the kernel. Every call is checked against the rights of the
/// handle's identity.
pub trait Host {
    /// One object as the kernel's object view: `room`, `created_by`, `parts`, `references`,
    /// `referencesTruncated` and `_version`.
    fn get(&self, id: &str) -> Result<Value, String>;
    /// `{"where", "after"?, "limit"?}` on a type; answers `{"items": [...], "next": id | null}`.
    fn query(&self, t: &str, filter: &Value) -> Result<Value, String>;
    /// May the identity do `art` (for example `write@tasks:Task`) on the object now?
    fn may(&self, id: &str, art: &str) -> Result<bool, String>;
    /// A handle on the same open order acting as the module's account `agathe:system` (only for
    /// operations that declare `impersonates: ["system"]`).
    fn carrier(&self) -> Result<Box<dyn Host + '_>, String>;
    /// What stands in the way of deleting `ids`, as `object.referenced` would name it:
    /// `{"blockers": [{"object", "type", "field", "target"}], "total", "more_hidden"}`, at most 100.
    /// In a delete hook, with the id of the deleted object: what still refers to it.
    fn blockers(&self, ids: &[&str]) -> Result<Value, String>;
    /// Apply operations in the open order (`[ops]` or `{"ops", "expectVersions"}`); returns
    /// `{local name: id}`. A call that fails aborts the whole order, also what earlier calls
    /// wrote: the kernel has no savepoints.
    fn order(&self, ops: &Value) -> Result<Value, String>;
}

/// A module error as the kernel expects it.
pub fn error(id: &str, status: u16, description: &str, hint: &str, params: Value) -> String {
    json!({ "error_id": id, "status": status, "description": description, "hint": hint, "params": params }).to_string()
}

fn part<'a>(view: &'a Value, t: &str) -> Option<&'a Map<String, Value>> {
    view["parts"].as_array()?.iter().find(|p| p["type"] == t)?["attributes"].as_object()
}

fn carries(view: &Value, t: &str) -> bool {
    view["parts"]
        .as_array()
        .is_some_and(|parts| parts.iter().any(|p| p["type"] == t))
}

fn first_end(view: &Value, end: &str) -> Option<String> {
    view["references"][end]
        .as_array()?
        .first()?
        .as_str()
        .map(String::from)
}

/// All IDs of objects of a type matching `where` (all readable ones if empty), page by page, at most
/// `budget`.
fn query_ids(host: &dyn Host, t: &str, filter: &str, budget: usize) -> Result<Vec<String>, String> {
    let mut out = vec![];
    let mut after = Value::Null;
    loop {
        let mut q = json!({ "limit": 100 });
        if !filter.is_empty() {
            q["where"] = json!(filter);
        }
        if !after.is_null() {
            q["after"] = after.clone();
        }
        let page = host.query(t, &q)?;
        for item in page["items"].as_array().into_iter().flatten() {
            if let Some(id) = item["id"].as_str() {
                out.push(id.to_string());
            }
        }
        after = page["next"].clone();
        if after.is_null() || out.len() >= budget {
            out.truncate(budget);
            return Ok(out);
        }
    }
}

fn internal(what: &str) -> String {
    error(
        "agathe.internal",
        500,
        what,
        "Report this to the operator.",
        json!({}),
    )
}

fn param<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params[key].as_str().filter(|s| !s.is_empty())
}

/// A fee class as the run needs it.
#[derive(Debug, Clone)]
struct Fee {
    amount: Value,
    revenue: String,
    zero: bool,
}

fn is_zero(money: &Value) -> bool {
    let a = match &money["amount"] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return false,
    };
    a.trim_start_matches(['-', '+'])
        .chars()
        .all(|c| c == '0' || c == '.')
}

/// The fee class and the version it was read in.
fn fee_of(host: &dyn Host, class: &str) -> Result<(Fee, Value), String> {
    let view = host.get(class)?;
    let f = part(&view, FEE_CLASS)
        .ok_or_else(|| internal("a membership points to an object that is not a fee class"))?;
    let name = f.get("name").cloned().unwrap_or(Value::Null);
    let Some(revenue) = first_end(&view, "revenueAccount") else {
        return Err(error(
            "agathe.no_revenue_account",
            422,
            "a fee class of the run has no revenue account",
            "Assign a revenue account to the fee class in the view of fee classes, then start the run again.",
            json!({ "feeClass": class, "name": name }),
        ));
    };
    let amount = f
        .get("annualFee")
        .cloned()
        .ok_or_else(|| internal("a fee class has no annual fee"))?;
    let zero = is_zero(&amount);
    let fee = Fee {
        amount,
        revenue,
        zero,
    };
    Ok((fee, view["_version"].clone()))
}

/// The next memberships of a run booked in portions, after the last one booked, and where the next
/// portion goes on (`None` after the last one).
fn portion(
    host: &dyn Host,
    filter: &str,
    after: Option<&str>,
) -> Result<(Vec<String>, Option<String>), String> {
    let mut q = json!({ "where": filter, "limit": PORTION });
    if let Some(after) = after {
        q["after"] = json!(after);
    }
    let page = host.query(MEMBERSHIP, &q)?;
    let ids = page["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_str().map(String::from))
        .collect();
    Ok((ids, page["next"].as_str().map(String::from)))
}

/// Most desks `agathe.desk_ambiguous` names.
pub const DESKS_NAMED: usize = 10;

fn desk_name(view: &Value) -> Value {
    part(view, DESK)
        .and_then(|d| d.get("name"))
        .cloned()
        .unwrap_or(Value::Null)
}

/// The room the drafts of a run are created in: the room of the desk given, or of the one desk the
/// caller reads.
fn desk_room(host: &dyn Host, params: &Value) -> Result<String, String> {
    let desk = match param(params, "desk") {
        Some(desk) => desk.to_string(),
        None => {
            let desks = query_ids(host, DESK, "", DESKS_NAMED)?;
            match desks.as_slice() {
                [] => {
                    return Err(error(
                        "agathe.no_desk",
                        422,
                        "you have no accounting desk to book the fee run at",
                        "Ask the head of accounting to create a desk for you, then start the run again.",
                        json!({}),
                    ));
                }
                [one] => one.clone(),
                several => {
                    let named: Vec<Value> = several
                        .iter()
                        .map(|d| {
                            let name = host.get(d).map(|v| desk_name(&v)).unwrap_or(Value::Null);
                            json!({ "id": d, "name": name })
                        })
                        .collect();
                    return Err(error(
                        "agathe.desk_ambiguous",
                        422,
                        "you have several accounting desks; the run does not know which to book at",
                        "Start the run again and pass the desk: {\"id\": \"<fee run>\", \"desk\": \"<desk>\"}.",
                        json!({ "desks": named }),
                    ));
                }
            }
        }
    };
    let view = host.get(&desk).ok().filter(|v| part(v, DESK).is_some());
    let Some(view) = view else {
        return Err(error(
            "agathe.not_a_desk",
            404,
            "the desk is not an accounting desk you can read",
            "Pass the ID of an accounting:Desk of yours, or leave `desk` out.",
            json!({ "desk": desk }),
        ));
    };
    first_end(&view, "room").ok_or_else(|| {
        error(
            "agathe.desk_without_room",
            409,
            "the desk has no room yet",
            "Ask the head of accounting to check the desk, then start the run again.",
            json!({ "desk": desk, "name": desk_name(&view) }),
        )
    })
}

/// Operation `run` (`{"id", "desk"?, "portion"?}` of a fee run): books the run as drafts in the
/// room of an accounting desk (see `desk_room`), in the caller's identity. A task attached by
/// `remind` ends with the booking: the module's account detaches it in the same order.
///
/// Without `portion` the whole run is one order. With `portion: true` a call books the next
/// `PORTION` memberships; the caller opens an explicit transaction, calls the operation in it until
/// `done`, and ends it. How far the run is stands in its `bookedUpTo` (the kernel's `next`), which only the transaction
/// sees: `check_run` refuses to make a run valid that is not booked to its end. Each portion expects
/// the versions of the fee classes it books, checked at the end of the transaction where the first
/// one given counts: a class changed between two portions refuses the end.
///
/// A run `withInvoices` marks its drafts `invoiceState: pending` and names in `missingDebtor` the
/// entries of members without billing data, which get no invoice until they have it.
///
/// The run is held first and read after that: of two callers at once the second one waits, or is
/// refused, and then finds the run booked.
pub fn run(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let Some(id) = param(params, "id") else {
        return Err(error(
            "agathe.missing_id",
            400,
            "the operation needs the fee run's id",
            "Pass {\"id\": \"<fee run>\"}.",
            json!({}),
        ));
    };
    let not_a_run = || {
        error(
            "agathe.not_a_fee_run",
            404,
            "the object is not a fee run",
            "Pass the ID of an agathe:FeeRun.",
            json!({ "id": id }),
        )
    };
    if !carries(&host.get(id)?, RUN) {
        return Err(not_a_run());
    }
    // held before it is read: who waited for another caller's booking then sees it
    host.order(&json!([{ "op": "hold", "id": id }]))?;
    let view = host.get(id)?;
    let r = part(&view, RUN).ok_or_else(not_a_run)?;
    if r.get("status").and_then(Value::as_str) != Some("planned") {
        return Err(error(
            "agathe.already_booked",
            409,
            "the fee run is already booked",
            "Plan a new fee run for another booking.",
            json!({ "id": id }),
        ));
    }
    let year = r
        .get("year")
        .and_then(Value::as_i64)
        .ok_or_else(|| internal("the fee run has no year"))?;
    let label = r
        .get("bookingText")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Membership fee")
        .to_string();
    let with_invoices = r.get("withInvoices") == Some(&json!(true));
    let posting = r
        .get("postingDate")
        .and_then(Value::as_str)
        .ok_or_else(|| internal("the fee run has no posting date"))?
        .to_string();
    let receivables = first_end(&view, "receivablesAccount")
        .ok_or_else(|| internal("the fee run has no receivables account"))?;
    // entries are created in the room of the caller's desk
    let room = desk_room(host, params)?;

    let years = query_ids(host, YEAR, &format!("year = {year}"), 1)?;
    let Some(fiscal_year) = years.first() else {
        return Err(error(
            "agathe.no_fiscal_year",
            422,
            "there is no fiscal year for the fee run's year",
            "Create the fiscal year in accounting first.",
            json!({ "id": id, "year": year }),
        ));
    };

    let filter =
        format!("entryDate <= '{year}-12-31' and (exitDate.empty() or exitDate >= '{year}-01-01')");
    let booked_up_to = r.get("bookedUpTo").and_then(Value::as_str);
    // a run begun in portions goes on in portions, whatever the call says
    let in_portions = params["portion"] == true || booked_up_to.is_some();
    let (memberships, next) = if in_portions {
        portion(host, &filter, booked_up_to)?
    } else {
        (query_ids(host, MEMBERSHIP, &filter, usize::MAX)?, None)
    };
    let mut expect = json!({ id: view["_version"] });

    let mut fees: HashMap<String, Fee> = HashMap::new();
    let mut ops = vec![];
    let mut skipped = 0;
    let mut booked = 0;
    let mut without_debtor = 0;
    let mut missing_debtor = vec![];
    for (i, m) in memberships.iter().enumerate() {
        let mview = host.get(m)?;
        let Some(class) = first_end(&mview, "feeClass") else {
            continue;
        };
        let fee = match fees.get(&class) {
            Some(f) => f.clone(),
            None => {
                let (f, version) = fee_of(host, &class)?;
                // every portion books the same fee: a class changed meanwhile refuses the end
                if in_portions {
                    expect[class.as_str()] = version;
                }
                fees.insert(class.clone(), f.clone());
                f
            }
        };
        if fee.zero {
            skipped += 1;
            continue;
        }
        let member = first_end(&mview, "member");
        let person = member.as_ref().and_then(|member| host.get(member).ok());
        let number = person
            .as_ref()
            .and_then(|v| {
                part(v, MEMBER)
                    .and_then(|p| p.get("memberNumber"))
                    .and_then(Value::as_str)
                    .map(String::from)
            })
            .unwrap_or_else(|| m.clone());
        // the member is the debtor when their person object carries billing data
        let debtor = member.filter(|_| person.as_ref().is_some_and(|v| part(v, DEBTOR).is_some()));
        let (e, d, c) = (format!("e{i}"), format!("d{i}"), format!("c{i}"));
        let mut entry = json!({
            "documentDate": posting, "postingDate": posting, "documentNumber": format!("FEE-{year}-{number}"),
            "text": format!("{label} {year} {number}"), "status": "draft",
            "dueDate": posting, "serviceStart": format!("{year}-01-01"), "serviceEnd": format!("{year}-12-31") });
        if with_invoices {
            // accounting does not finalize it before whoever issues the invoice has set its number
            entry["invoiceState"] = json!("pending");
        }
        ops.push(json!({ "op": "create", "ref": e, "room": room, "types": { ENTRY: entry } }));
        ops.push(json!({ "op": "link", "reference": "accounting:JournalEntry.fiscalYear", "from": e, "to": fiscal_year }));
        match &debtor {
            Some(debtor) => ops.push(json!({ "op": "link", "reference": "accounting:JournalEntry.debtor", "from": e, "to": debtor })),
            None => {
                without_debtor += 1;
                missing_debtor.push((e.clone(), number));
            }
        }
        for (line, side, account) in [(&d, "debit", &receivables), (&c, "credit", &fee.revenue)] {
            ops.push(json!({ "op": "create", "ref": line, "room": room, "types": { LINE: { "side": side, "amount": fee.amount } } }));
            ops.push(json!({ "op": "link", "reference": "accounting:JournalLine.entry", "from": line, "to": e }));
            ops.push(json!({ "op": "link", "reference": "accounting:JournalLine.account", "from": line, "to": account }));
        }
        ops.push(
            json!({ "op": "link", "reference": "agathe:FeeRun.entries", "from": id, "to": e }),
        );
        booked += 1;
    }
    let done = next.is_none();
    let state = match &next {
        Some(next) => json!({ "bookedUpTo": next }),
        None if booked_up_to.is_some() => json!({ "status": "booked", "bookedUpTo": null }),
        None => json!({ "status": "booked" }),
    };
    ops.push(json!({ "op": "update", "id": id, "types": { RUN: state } }));
    let created = host.order(&json!({ "ops": ops, "expectVersions": expect }))?;
    if done {
        end_task(host, id, None)?;
    }
    let entries: Vec<Value> = (0..memberships.len())
        .filter_map(|i| created.get(format!("e{i}")).cloned())
        .collect();
    let mut answer = json!({ "id": id, "done": done, "booked": booked, "skipped": skipped, "withoutDebtor": without_debtor, "entries": entries });
    if with_invoices {
        // no invoice without billing data: name whose is missing
        answer["missingDebtor"] = missing_debtor
            .iter()
            .map(|(e, number)| json!({ "entry": created[e.as_str()], "memberNumber": number }))
            .collect();
    }
    Ok(answer)
}

/// Operation `cancel` (`{"id"}` of a planned fee run): deletes the run in the caller's identity,
/// which needs `delete` on `agathe:FeeRun`. A task attached by `remind` is ended first, by the
/// module's account in the same order (see `end_task`): a plain delete would need `delete` on every
/// type the run carries. A booked run is not cancelled.
pub fn cancel(host: &dyn Host, params: &Value) -> Result<Value, String> {
    let Some(id) = param(params, "id") else {
        return Err(error(
            "agathe.missing_id",
            400,
            "the operation needs the fee run's id",
            "Pass {\"id\": \"<fee run>\"}.",
            json!({}),
        ));
    };
    let view = host.get(id)?;
    let Some(r) = part(&view, RUN) else {
        return Err(error(
            "agathe.not_a_fee_run",
            404,
            "the object is not a fee run",
            "Pass the ID of an agathe:FeeRun.",
            json!({ "id": id }),
        ));
    };
    if r.get("status").and_then(Value::as_str) != Some("planned") {
        return Err(error(
            "agathe.already_booked",
            409,
            "the fee run is already booked and is not cancelled",
            "Reverse its journal entries in accounting instead.",
            json!({ "id": id }),
        ));
    }
    // the version read guards the first write: the end of the task if there is one, else the delete
    // (a run booked between the caller's read and the account's order is caught by it)
    let ended = end_task(host, id, Some(&view["_version"]))?;
    let delete = json!([{ "op": "delete", "id": id }]);
    host.order(&if ended {
        delete
    } else {
        json!({ "ops": delete, "expectVersions": { id: view["_version"] } })
    })?;
    Ok(json!({ "id": id, "cancelled": true, "taskEnded": ended }))
}

fn hook_only(params: &Value, op: &str) -> Result<(), String> {
    if param(params, "phase").is_some() {
        return Ok(());
    }
    Err(error(
        "agathe.hook_only",
        400,
        "this operation runs only as a hook of the module",
        "Use the module's operations instead.",
        json!({ "op": op }),
    ))
}

fn not_checkable(id: &str) -> String {
    error(
        "agathe.not_checkable",
        409,
        "the module cannot read the fee run to check whether it is booked",
        "Place the run in the room of the module, then try again.",
        json!({ "id": id }),
    )
}

/// Hook `before` on `delete` (also `detach`) and `update` of a fee run, reading as the module's
/// account: a booked run is the record of its booking, so it is not deleted and its status does not
/// change any more. A run the account cannot read is not let through. A caller who cannot read the
/// run gets the kernel's error, not the reason.
pub fn guard_run(host: &dyn Host, params: &Value) -> Result<Value, String> {
    hook_only(params, "guardRun")?;
    let Some(id) = param(params, "id") else {
        return Ok(json!({}));
    };
    if param(params, "on") == Some("update") {
        let status = params["op"]["types"][RUN].get("status");
        if status.is_none_or(|s| s == "booked") {
            return Ok(json!({}));
        }
    }
    let Ok(view) = host.carrier()?.get(id) else {
        host.get(id)?;
        return Err(not_checkable(id));
    };
    let status = part(&view, RUN).and_then(|r| r.get("status"));
    if status.and_then(Value::as_str) != Some("booked") {
        return Ok(json!({}));
    }
    host.get(id)?;
    Err(error(
        "agathe.booked_run_stays",
        409,
        "the fee run is booked: it is not deleted and its status does not change",
        "Correct the booking in accounting: delete drafts, reverse finalized entries. The run stays as its record.",
        json!({ "id": id }),
    ))
}

/// Transaction hook on fee runs (`create`, `attach`, `update`), once at the end of an order or of an
/// explicit transaction: a run booked in portions becomes valid only when all of it is booked, that
/// is, with `bookedUpTo` empty again. It reads as the module's account; a run that account cannot
/// read is refused.
pub fn check_run(host: &dyn Host, params: &Value) -> Result<Value, String> {
    hook_only(params, "checkRun")?;
    let carrier = host.carrier()?;
    for c in params["changed"].as_array().into_iter().flatten() {
        let (Some(id), false) = (c["id"].as_str(), c["deleted"] == true) else {
            continue;
        };
        let view = carrier.get(id).map_err(|_| not_checkable(id))?;
        if part(&view, RUN).is_some_and(|r| r.get("bookedUpTo").is_some_and(|b| !b.is_null())) {
            return Err(error(
                "agathe.run_incomplete",
                409,
                "the fee run is booked only in part",
                "Call run in the same transaction until it answers done, then end the transaction.",
                json!({ "id": id }),
            ));
        }
    }
    Ok(json!({}))
}

/// Hook `after` on `create` of a fee run: a clone comes without a status, whatever its source had
/// booked, and is set to planned, as the module's account.
pub fn plan_clone(host: &dyn Host, params: &Value) -> Result<Value, String> {
    hook_only(params, "planClone")?;
    if let (Some(id), Some(_)) = (param(params, "id"), param(params, "clonedFrom")) {
        host.carrier()?.order(&json!([
            { "op": "update", "id": id, "types": { RUN: { "status": "planned" } } }
        ]))?;
    }
    Ok(json!({}))
}

/// Hook `after` on `delete` of `accounting:JournalEntry`: takes a deleted draft out of its fee run, as
/// the module's account, since who may delete a draft need not see the run. The kernel names the run
/// (`blockers`); an entry belongs to one run at most.
pub fn release_entry(host: &dyn Host, params: &Value) -> Result<Value, String> {
    hook_only(params, "releaseEntry")?;
    let Some(id) = param(params, "id") else {
        return Ok(json!({}));
    };
    if params["op"]["op"] == "detach" {
        return Ok(json!({})); // the object is still there
    }
    let carrier = host.carrier()?;
    let left = carrier.blockers(&[id])?;
    let run = left["blockers"]
        .as_array()
        .into_iter()
        .flatten()
        // a link of another open transaction is not ours to end; the kernel refuses the delete
        .find(|b| {
            b["type"] == RUN
                && b["field"] == "entries"
                && b["target"] == id
                && b["transaction"].is_null()
        });
    if let Some(run) = run {
        carrier.order(&json!([
            { "op": "unlink", "id": run["object"], "end": "entries", "target": id }
        ]))?;
    }
    Ok(json!({}))
}

/// Ends the task of a fee run that is booked or cancelled, as the module's account and in the same
/// open order as the caller's writes: a failed call aborts the whole order, also what the caller
/// wrote. It always goes through the module's account, and that account reads the run itself: the
/// caller may not see a task (or a deadline on it) that is there, and the module's account passes
/// every version of the rule of `tasks` on attaching and detaching the task part, as does anyone
/// who may write the whole object. `expect` is the run's version for the account's order. Answers
/// whether there was a task.
fn end_task(host: &dyn Host, id: &str, expect: Option<&Value>) -> Result<bool, String> {
    let carrier = host.carrier()?;
    let view = carrier.get(id)?;
    if !carries(&view, TASK) {
        return Ok(false);
    }
    // the links first, then the part
    let mut ops: Vec<Value> = TASK_ENDS
        .iter()
        .map(|(reference, end)| json!({ "op": "unlink", "reference": reference, "id": id, "end": end }))
        .collect();
    // a deadline is a facet that requires the task. The other facets of `tasks`, the marker
    // tasks:Open and the record tasks:Escalation, go with the task: `tasks` detaches them itself in
    // the same order, as its own account. A facet of another module that requires tasks:Task would
    // block the detach (`type.precondition`); none exists today
    if carries(&view, DEADLINE) {
        ops.push(json!({ "op": "detach", "id": id, "type": DEADLINE }));
    }
    ops.push(json!({ "op": "detach", "id": id, "type": TASK }));
    carrier.order(&match expect {
        Some(v) => json!({ "ops": ops, "expectVersions": { id: v } }),
        None => Value::Array(ops),
    })?;
    Ok(true)
}

/// The message of the task of a due fee run.
pub fn subject(year: &Value) -> String {
    format!("Fee run {year} is due for booking")
}

/// Schedule `remind` (daily, as the module's account `agathe:system`): attaches `tasks:Task` to
/// each planned fee run whose reminder date has come and that carries no task yet, with the role
/// `agathe:treasurer`, the message in `subject` and the posting date as `dueDate`; no assignees.
/// The order expects the versions of the runs it read, so a run changed meanwhile makes the day's
/// order fail and the next day tries again.
///
/// Only on a day with nothing to attach does it cancel the open separate reminder tasks of
/// versions before 0.5.0, those it may write, in an order of their own: as a failed call aborts
/// the whole order, an old task that cannot be cancelled never holds up a new reminder.
pub fn remind(host: &dyn Host) -> Result<Value, String> {
    let mut ops = vec![];
    let mut versions = Map::new();
    let mut reminded = vec![];
    for id in query_ids(
        host,
        RUN,
        "status = 'planned' and reminderDate <= today() and _frozen = false",
        REMIND_SCAN,
    )? {
        if reminded.len() >= REMIND_BUDGET {
            break;
        }
        let view = host.get(&id)?;
        let Some(r) = part(&view, RUN) else { continue };
        if r.get("status").and_then(Value::as_str) != Some("planned") || carries(&view, TASK) {
            continue;
        }
        let year = r.get("year").cloned().unwrap_or(Value::Null);
        let mut values = json!({ "subject": subject(&year), "status": "open", "role": ROLE });
        if let Some(date) = r.get("postingDate").and_then(Value::as_str) {
            values["dueDate"] = json!(date);
        }
        ops.push(json!({ "op": "attach", "id": id, "type": TASK, "values": values }));
        versions.insert(id.clone(), view["_version"].clone());
        reminded.push(json!(id));
    }
    if !ops.is_empty() {
        host.order(&json!({ "ops": ops, "expectVersions": versions }))?;
        return Ok(json!({ "reminded": reminded, "cancelled": [], "legacyDeferred": true }));
    }
    let mut cancelled = vec![];
    let mut skipped = vec![];
    for task in query_ids(host, TASK, LEGACY_FILTER, LEGACY_SCAN)? {
        if cancelled.len() >= LEGACY_BUDGET {
            break;
        }
        if host.may(&task, "write@tasks:Task")? {
            cancelled.push(task);
        } else {
            skipped.push(task);
        }
    }
    if !cancelled.is_empty() {
        let ops: Vec<Value> = cancelled
            .iter()
            .map(|t| json!({ "op": "update", "id": t, "types": { TASK: { "status": "cancelled" } } }))
            .collect();
        host.order(&Value::Array(ops))?;
    }
    Ok(json!({ "reminded": reminded, "cancelled": cancelled, "skipped": skipped }))
}

#[cfg(test)]
mod tests;
