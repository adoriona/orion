export type ShowError = (message: string | null) => void;

const VITE_ERROR = "vite:error";
const VITE_AFTER_UPDATE = "vite:afterUpdate";

export function errorOverlay(errors: HTMLElement | null | undefined): ShowError {
  return (message) => {
    if (!errors) return;
    errors.textContent = message ?? "";
    errors.hidden = message === null;
    if (message) console.error(message);
  };
}

export function showBuildErrors(showError: ShowError): void {
  if (!import.meta.hot) return;
  import.meta.hot.on(VITE_ERROR, (payload: { err: { message: string } }) =>
    showError(payload.err.message),
  );
  import.meta.hot.on(VITE_AFTER_UPDATE, () => showError(null));
}
