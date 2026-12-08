import { aspect } from "@i3cm/lib";

/*
 * `icons` gives the icon of each type a view shows (files under ui/icons/ of the package); an object
 * with several types shows them side by side, ordered by the types' icon weight. The node of each
 * view has an icon of its own as well: ui/icons/view-<view>.svg.
 * TODO: the kernel has no field yet for the icon of a view's node; name it here once it has one.
 */

/** Fee runs by year, with the entries they booked. */
export const feeRuns = aspect("feeRuns", {
  entry: { type: "agathe:FeeRun", groupBy: ["year.toString()"] },
  icons: { "agathe:FeeRun": "fee-run.svg" },
  nodes: {
    "agathe:FeeRun": {
      attributes: { year: "year", postingDate: "postingDate", reminderDate: "reminderDate", status: "status", bookingText: "bookingText",
        entryCount: "entries.count()" },
      tabs: {
        receivablesAccount: { path: "receivablesAccount" },
        entries: { path: "entries", columns: { documentNumber: "documentNumber", status: "status" } },
      },
    },
  },
});

/** Fee classes without a revenue account: a fee run stops on them. */
export const unassigned = aspect("unassigned", {
  entry: { type: "agathe:FeeClassPosting", where: "@unassigned" },
  icons: { "agathe:FeeClassPosting": "fee-class-posting.svg", "members:FeeClass": "fee-class.svg" },
  nodes: {
    "agathe:FeeClassPosting": { attributes: { name: "name", annualFee: "annualFee", active: "active" } },
  },
});

/** Fee classes with their revenue account. */
export const feeClasses = aspect("feeClasses", {
  entry: { type: "agathe:FeeClassPosting" },
  icons: { "agathe:FeeClassPosting": "fee-class-posting.svg", "members:FeeClass": "fee-class.svg" },
  nodes: {
    "agathe:FeeClassPosting": {
      attributes: { name: "name", annualFee: "annualFee", active: "active" },
      tabs: { revenueAccount: { path: "revenueAccount", columns: { number: "number", name: "name" } } },
    },
  },
});
