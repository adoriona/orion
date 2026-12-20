interface RankedRule {
  selector: string;
  specificity: number;
}

export function matchingRules<T extends RankedRule>(
  rules: readonly T[],
  matches: (selector: string) => boolean,
): T[] {
  const matched = rules.filter((rule) => matches(rule.selector));
  // Array sort is stable, so rules of equal specificity keep sheet order like the core.
  // oxlint-disable-next-line unicorn/no-array-sort -- sorts the fresh array filter returned
  return matched.sort((a, b) => a.specificity - b.specificity);
}
