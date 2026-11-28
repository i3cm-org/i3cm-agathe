import type { ProfileDef, FilterDef } from "@i3cm/lib";

/** Customizing module of the association "Agathe": links membership fees to accounting. */
export const module = { name: "agathe", requires: ["base", "members", "accounting", "tasks"] };
export const rooms: string[] = ["agathe"];
export const profiles: ProfileDef[] = [
  /** The treasurer plans fee runs and assigns revenue accounts to fee classes. */
  { name: "treasurer", includes: ["members:reader", "accounting:clerk"], rights: [
    { sign: "+", art: ["read", "write", "create", "delete"], types: ["agathe:FeeRun"], room: "agathe" },
    { sign: "+", art: ["read", "write"], types: ["agathe:FeeClassPosting"], room: "members" },
    { sign: "+", art: ["place", "remove"], types: ["agathe:FeeRun"], room: "agathe" } ] },
];
export const filters: Record<string, FilterDef> = {
  planned: { type: "agathe:FeeRun", where: "status = 'planned'" },
  /** Fee classes without a revenue account: a fee run would stop on them. */
  unassigned: { type: "agathe:FeeClassPosting", where: "revenueAccount.empty()" },
};
