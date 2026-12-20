const PLACEHOLDER = "Your name";

export function Name({ value, onChange }: { value: string; onChange: (name: string) => void }) {
  return (
    <input
      className="field"
      value={value}
      placeholder={PLACEHOLDER}
      onChange={(event) => onChange(event.target.value)}
    />
  );
}
