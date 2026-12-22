// Joins class names, leaving out the empty ones: what a component adds to the classes its caller gives it.

/** The class names that are strings and not empty, joined by spaces, or undefined when there are none. */
export function cx(...names: (string | false | null | undefined)[]): string | undefined {
  const joined = names.filter((name): name is string => typeof name === "string" && name !== "").join(" ");
  return joined === "" ? undefined : joined;
}
