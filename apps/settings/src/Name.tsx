const PLACEHOLDER = "Your name";

export function Name({
  value,
  onChange,
  labelledBy,
}: {
  value: string;
  onChange: (name: string) => void;
  labelledBy: string;
}) {
  return (
    <input
      className="field"
      value={value}
      placeholder={PLACEHOLDER}
      aria-labelledby={labelledBy}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}
