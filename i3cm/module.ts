import type { ProfileDef, FilterDef, OperationDef, ScheduleDef, CarrierDef, PageDef } from "@i3cm/lib";

/** Customizing module of the association "Agathe": links membership fees to accounting. */
export const module = { name: "agathe", requires: ["base", "members", "accounting", "tasks"], version: "0.5.0", minKernel: "0.12.8" };
/**
 * First colour of the module on the colour circle of the tenant's colour scheme; the scheme counts
 * on from there and starts again at 0 after its last number.
 */
export const color = { start: 19 };
export const rooms: string[] = ["agathe"];
export const profiles: ProfileDef[] = [
  /**
   * The treasurer plans fee runs and assigns revenue accounts to fee classes. Like every clerk, the
   * treasurer books at an accounting desk, which the head of accounting creates. It is the
   * responsible role of a due fee run: it reads and works on the task attached to the run, and
   * booking the run detaches the task (`delete`), with a deadline someone put on it.
   */
  { name: "treasurer", assign: "person", includes: ["members:reader", "accounting:clerk"], rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["agathe:FeeRun"], room: "agathe" },
    { sign: "+", art: ["read", "write", "delete"], types: ["tasks:Task"], room: "agathe" },
    { sign: "+", art: ["read", "delete"], types: ["tasks:Deadline"], room: "agathe" },
    { sign: "+", art: ["read", "write"], types: ["agathe:FeeClassPosting"], room: "members" } ] },
  /**
   * Only for the module's account: attaches the task to due fee runs and cancels the reminder tasks
   * of versions before 0.5.0, all in the room `agathe`. `write` serves only the cancelling, and goes
   * with it once no tenant holds such a task.
   */
  { name: "system", assign: "account", rights: [
    { sign: "+", art: ["read"], types: ["agathe:FeeRun"], room: "agathe" },
    { sign: "+", art: ["read", "create", "write"], types: ["tasks:Task"], room: "agathe" } ] },
];
/** The module's own account: runs the reminder schedule, and so writes the role of the tasks. */
export const carriers: CarrierDef[] = [ { name: "system", profiles: ["system"] } ];
/**
 * `run` books a fee run at an accounting desk and detaches its task; `remind` attaches `tasks:Task`
 * with the role `agathe:treasurer` to each planned fee run whose reminder date has come.
 */
export const operations: OperationDef[] = [ { name: "run" }, { name: "remind" } ];
export const schedules: ScheduleDef[] = [ { op: "remind", rrule: "FREQ=DAILY" } ];
export const filters: Record<string, FilterDef> = {
  planned: { type: "agathe:FeeRun", where: "status = 'planned'" },
  /** Fee classes without a revenue account: a fee run would stop on them. */
  unassigned: { type: "agathe:FeeClassPosting", where: "revenueAccount.empty()" },
};
/**
 * `setup` (module administration): the treasurer sees each fee class with its revenue account and
 * the fee classes that still lack one. The page only reads; the revenue account is set in the
 * views, and the server checks every request.
 */
export const pages: PageDef[] = [
  { name: "setup", level: "moduleadmin", title: "Revenue accounts of the fee classes", titleKey: "agathe-page-setup",
    requires: { profiles: ["treasurer"] } },
];
