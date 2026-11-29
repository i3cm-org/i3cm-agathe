import { aspect } from "@i3cm/lib";

/** Fee runs by year, with the entries they booked. */
export const feeRuns = aspect("feeRuns", {
  entry: { type: "agathe:FeeRun", groupBy: ["year.toString()"] },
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
  nodes: {
    "agathe:FeeClassPosting": { attributes: { name: "name", annualFee: "annualFee", active: "active" } },
  },
});

/** Fee classes with their revenue account. */
export const feeClasses = aspect("feeClasses", {
  entry: { type: "agathe:FeeClassPosting" },
  nodes: {
    "agathe:FeeClassPosting": {
      attributes: { name: "name", annualFee: "annualFee", active: "active" },
      tabs: { revenueAccount: { path: "revenueAccount", columns: { number: "number", name: "name" } } },
    },
  },
});
