const PIPS = 10;

export function Bar({ kind, value, max }: { kind: string; value: number; max: number }) {
  const filled = max > 0 ? Math.ceil((value / max) * PIPS) : 0;
  return (
    <div className={`bar ${kind}`}>
      {Array.from({ length: PIPS }, (_, index) => (
        <span key={index} className={index < filled ? "pip on" : "pip"} />
      ))}
    </div>
  );
}
