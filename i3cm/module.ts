import type { ProfileDef, FilterDef, OperationDef, HookDef, ScheduleDef, CarrierDef, PageDef } from "@i3cm/lib";

/** Customizing module of the association "Agathe": links membership fees to accounting. */
export const module = { name: "agathe", requires: ["base", "members", "accounting", "tasks"], version: "0.7.0", minKernel: "0.13.0-alpha.2" };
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
   * responsible role of a due fee run: it reads and works on the task attached to the run. Booking
   * the run ends the task, through the module's account.
   */
  { name: "treasurer", assign: "person", includes: ["members:reader", "accounting:clerk"], rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["agathe:FeeRun"], room: "agathe" },
    { sign: "+", art: ["read", "write"], types: ["tasks:Task"], room: "agathe" },
    { sign: "+", art: ["read", "write"], types: ["agathe:FeeClassPosting"], room: "members" } ] },
  /**
   * Only for the module's account, all in the room `agathe`: attaches the task to due fee runs
   * (`create`), ends it when `run` books or `cancel` deletes the run (`write` to end its links,
   * `delete` to detach it and a deadline put on it), and cancels the reminder tasks of versions
   * before 0.5.0 (`write`).
   */
  { name: "system", assign: "account", rights: [
    { sign: "+", art: ["read", "write"], types: ["agathe:FeeRun"], room: "agathe" },
    { sign: "+", art: ["read", "create", "write", "delete"], types: ["tasks:Task"], room: "agathe" },
    { sign: "+", art: ["read", "delete"], types: ["tasks:Deadline"], room: "agathe" } ] },
];
/**
 * The module's own account: runs the reminder schedule (and so writes the role of the tasks) and
 * ends the task when `run` books or `cancel` deletes a run.
 */
export const carriers: CarrierDef[] = [ { name: "system", profiles: ["system"] } ];
/**
 * `run` books a fee run at an accounting desk in the caller's identity and ends its task as the
 * module's account, in the same order; `cancel` likewise ends the task of a planned fee run and
 * deletes the run in the caller's identity; `remind` attaches `tasks:Task` with the role
 * `agathe:treasurer` to each planned fee run whose reminder date has come. `guardRun` keeps booked
 * fee runs from being deleted or set back to planned; `checkRun` keeps a run that is booked only in
 * part from becoming valid.
 */
export const operations: OperationDef[] = [
  { name: "run", impersonates: ["system"] },
  { name: "cancel", impersonates: ["system"] },
  { name: "remind" },
  { name: "guardRun", impersonates: ["system"], hookOnly: true },
  { name: "checkRun", impersonates: ["system"], hookOnly: true },
  { name: "releaseEntry", impersonates: ["system"], hookOnly: true },
  { name: "planClone", impersonates: ["system"], hookOnly: true },
];
export const hooks: HookDef[] = [
  { type: "agathe:FeeRun", on: "delete", phase: "before", op: "guardRun" },
  { type: "agathe:FeeRun", on: "update", phase: "before", op: "guardRun" },
  { type: "agathe:FeeRun", phase: "transaction", on: ["create", "attach", "update"], op: "checkRun" },
  { type: "accounting:JournalEntry", on: "delete", phase: "after", op: "releaseEntry" },
  { type: "agathe:FeeRun", on: "create", phase: "after", op: "planClone" },
];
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
