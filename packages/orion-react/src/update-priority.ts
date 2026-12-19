import {
  DefaultEventPriority,
  DiscreteEventPriority,
  NoEventPriority,
} from "react-reconciler/constants.js";

const DISCRETE_EVENT = "click";
const DISCRETE_EVENT_PREFIX = "pointer";

let currentPriority: number = NoEventPriority;

export function getCurrentUpdatePriority(): number {
  return currentPriority;
}

export function setCurrentUpdatePriority(priority: number): void {
  currentPriority = priority;
}

export function resolveUpdatePriority(): number {
  return currentPriority !== NoEventPriority ? currentPriority : DefaultEventPriority;
}

function priorityForEvent(type: string): number {
  const discrete = type === DISCRETE_EVENT || type.startsWith(DISCRETE_EVENT_PREFIX);
  return discrete ? DiscreteEventPriority : DefaultEventPriority;
}

export function runWithEventPriority(run: () => void, type: string): void {
  const previous = currentPriority;
  currentPriority = priorityForEvent(type);
  try {
    run();
  } finally {
    currentPriority = previous;
  }
}
