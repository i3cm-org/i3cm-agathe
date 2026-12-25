import { ns, requires, imprintsOn, indexed, noClone, defaultView, iconWeight, Ref, Enum, LocalDate, Int } from "@i3cm/lib";
import { FeeClass } from "@i3cm/members";
import { Account, JournalEntry } from "@i3cm/accounting";

/**
 * The booking part of a fee class: the revenue account its fees are credited to. Every fee class
 * carries this part, also those that existed before this module was activated. Its icon weighs
 * less than a standalone type's, so it stands behind the icon of the fee class.
 */
@ns("agathe") @requires(FeeClass) @imprintsOn(FeeClass)
@defaultView({ icon: "fee-class-posting.svg", views: ["agathe:feeClasses"] }) @iconWeight(10)
export class FeeClassPosting {
  revenueAccount?: Ref<Account, "feeClasses">;
}

/**
 * A fee run for one year: books the annual fees of all memberships active in that year as draft
 * journal entries, one per membership, debiting the receivables account and crediting the revenue
 * account of the membership's fee class.
 */
@ns("agathe") @defaultView({ icon: "fee-run.svg", views: ["agathe:feeRuns"] }) @iconWeight(50)
export class FeeRun {
  @indexed year!: Int;
  /** Posting date of the entries. */
  @indexed postingDate!: LocalDate;
  /** From this day on the fee run carries a task for the treasurer's role, until it is booked. */
  @indexed reminderDate!: LocalDate;
  receivablesAccount!: Ref<Account, "feeRuns">;
  /** Not taken over by a clone: the module sets the clone to planned. */
  @indexed @noClone status!: Enum<"planned" | "booked">;
  /** Text of the entries before year and member number, in the club's language; "Membership fee" if empty. */
  bookingText?: string;
  /**
   * The fees are invoiced: `run` marks its drafts as waiting for their invoice, and `accounting`
   * does not finalize them before. Any module that issues invoices for waiting entries can take
   * them over.
   */
  withInvoices?: boolean;
  /**
   * The last membership read, while a transaction books the run in portions; empty before and
   * after. Written by the operation `run` only.
   */
  @noClone bookedUpTo?: string;
  @noClone entries!: Ref<JournalEntry, "feeRun">[];
}
