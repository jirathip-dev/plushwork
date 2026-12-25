export interface Ways {
  start(): void;
  ask(): void;
  never(): void;
}

function wantsLess(): boolean {
  const line: unknown = Reflect.get(navigator, "connection");
  const saves = typeof line === "object" && line !== null && Reflect.get(line, "saveData") === true;
  return saves || matchMedia("(prefers-reduced-motion: reduce)").matches || matchMedia("(prefers-reduced-data: reduce)").matches;
}

export function begin({ start, ask, never }: Ways): void {
  const button = document.querySelector<HTMLButtonElement>("#begin");
  const go = () => {
    if (button) button.hidden = true;
    start();
  };
  if (!("gpu" in navigator)) never();
  else if (wantsLess()) {
    ask();
    if (button) button.hidden = false;
    button?.addEventListener("click", go);
  } else if (document.readyState === "complete") go();
  else addEventListener("load", go, { once: true });
}
