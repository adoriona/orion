import { useHostCommand } from "@adoriona/orion-react";

export function Toggle({
  name,
  value,
  onError,
  labelledBy,
}: {
  name: string;
  value: boolean;
  onError: (error: Error) => void;
  labelledBy: string;
}) {
  const toggle = useHostCommand("settings.toggle");
  const onClick = () => {
    toggle({ key: name }).catch(onError);
  };
  return (
    <button
      className={value ? "switch on" : "switch"}
      role="switch"
      aria-checked={value}
      aria-labelledby={labelledBy}
      onClick={onClick}
    >
      <span className="knob" />
    </button>
  );
}
