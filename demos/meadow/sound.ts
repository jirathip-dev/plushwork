export interface Part {
  rang(): Iterable<number>;
  sound(number: number, rate: number): Iterable<number>;
  gone(): Iterable<number>;
}

const PARTS = ["rang", "sound", "gone"];
const LOUD = 0.8;

export function isPart(x: unknown): x is Part {
  return typeof x === "object" && x !== null && PARTS.every((part) => typeof Reflect.get(x, part) === "function");
}

export interface Output {
  readonly rate: number;
  ready(): boolean;
  wake(): void;
  loud(level: number): void;
  keep(samples: Float32Array<ArrayBuffer>): () => void;
}

export interface Speaker {
  wake(): void;
  mute(quiet: boolean): void;
  play(numbers: Iterable<number>): void;
}

export function browser(): Output {
  const context = new AudioContext();
  const level = context.createGain();
  level.connect(context.destination);
  return {
    rate: context.sampleRate,
    ready: () => context.state === "running",
    wake: () => void context.resume(),
    loud: (to) => level.gain.setTargetAtTime(to, context.currentTime, 0.02),
    keep(samples) {
      const kept = context.createBuffer(1, Math.max(1, samples.length), context.sampleRate);
      kept.copyToChannel(samples, 0);
      return () => {
        const one = context.createBufferSource();
        one.buffer = kept;
        one.connect(level);
        one.start();
      };
    },
  };
}

export function speaker(part: Pick<Part, "sound">, open: () => Output): Speaker {
  const made = new Map<number, () => void>();
  let output: Output | undefined;
  let quiet = false;

  const start = (out: Output, number: number) => {
    const one = made.get(number) ?? out.keep(Float32Array.from(part.sound(number, out.rate)));
    made.set(number, one);
    one();
  };

  return {
    wake() {
      if (!output) {
        output = open();
        output.loud(quiet ? 0 : LOUD);
      }
      if (!output.ready()) output.wake();
    },
    mute(on) {
      quiet = on;
      output?.loud(on ? 0 : LOUD);
    },
    play(numbers) {
      if (!output || quiet || !output.ready()) return;
      for (const number of numbers) start(output, number);
    },
  };
}
