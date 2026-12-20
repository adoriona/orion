import type { ReactNode } from "react";

const LABEL_ID_PREFIX = "label-";

/** Id of a row's label, so its control can say `aria-labelledby` like a `<label for>`. */
export const labelId = (label: string): string => LABEL_ID_PREFIX + label.toLowerCase();

export function Row({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="row">
      <span className="label" id={labelId(label)}>
        {label}
      </span>
      <div className="control">{children}</div>
    </div>
  );
}
