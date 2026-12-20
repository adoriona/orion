import { useHostCommand } from "@adoriona/orion-react";

export function Toggle({
  name,
  value,
  onError,
}: {
  name: string;
  value: boolean;
  onError: (error: Error) => void;
}) {
  const toggle = useHostCommand("settings.toggle");
  const onClick = () => {
    toggle({ key: name }).catch(onError);
  };
  return (
    <button className={value ? "switch on" : "switch"} onClick={onClick}>
      <span className="knob" />
    </button>
  );
}
