//! The agathe module's code as a WebAssembly component (world `i3cm:module`): dispatches
//! operations and schedules by name to `agathe-logic`, with the kernel's connection as host.

wit_bindgen::generate!({ path: "../wit", world: "module" });

use agathe_logic::Host;
use serde_json::{Value, json};

struct Agathe;

/// The kernel's connection of the call, or a handle of the module's account on the same order.
enum Kernel<'a> {
    Call(&'a Connection),
    Carrier(Connection),
}

impl Kernel<'_> {
    fn c(&self) -> &Connection {
        match self {
            Kernel::Call(c) => c,
            Kernel::Carrier(c) => c,
        }
    }
}

fn parse(text: Result<String, String>) -> Result<Value, String> {
    serde_json::from_str(&text?).map_err(|e| e.to_string())
}

impl Host for Kernel<'_> {
    fn get(&self, id: &str) -> Result<Value, String> {
        parse(self.c().get(id))
    }

    fn query(&self, t: &str, filter: &Value) -> Result<Value, String> {
        parse(self.c().query(t, &filter.to_string()))
    }

    fn may(&self, id: &str, art: &str) -> Result<bool, String> {
        self.c().may(id, art, None)
    }

    fn carrier(&self) -> Result<Box<dyn Host + '_>, String> {
        let handle = self.c().impersonate("system")?;
        Ok(Box::new(Kernel::Carrier(handle)))
    }

    fn blockers(&self, ids: &[&str]) -> Result<Value, String> {
        parse(
            self.c()
                .blockers(&ids.iter().map(|i| i.to_string()).collect::<Vec<_>>()),
        )
    }

    fn order(&self, ops: &Value) -> Result<Value, String> {
        parse(self.c().order(&ops.to_string()))
    }
}

impl Guest for Agathe {
    fn run(conn: &Connection, op: String, params: String) -> Result<String, String> {
        let params: Value = serde_json::from_str(&params).unwrap_or(Value::Null);
        let host = Kernel::Call(conn);
        let out = match op.as_str() {
            "run" => agathe_logic::run(&host, &params),
            "cancel" => agathe_logic::cancel(&host, &params),
            "remind" => agathe_logic::remind(&host),
            "guardRun" => agathe_logic::guard_run(&host, &params),
            "checkRun" => agathe_logic::check_run(&host, &params),
            "planClone" => agathe_logic::plan_clone(&host, &params),
            "releaseEntry" => agathe_logic::release_entry(&host, &params),
            other => Err(agathe_logic::error(
                "agathe.unknown_operation",
                404,
                "no such operation",
                "See the operations in the module's README.",
                json!({ "op": other }),
            )),
        };
        out.map(|v| v.to_string())
    }
}

export!(Agathe);
