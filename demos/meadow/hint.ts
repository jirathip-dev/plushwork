const ALL = 3;
const INSIDE = 0.85;

export function hint([wound = 0, friends = 0, way = 0, edge = 0.5]: readonly number[]): string {
  if (wound < 1) {
    const words = wound < 0.01 ? "Go to the glowing spool" : "Keep going, it winds up as you follow";
    if (Math.abs(way) < edge * INSIDE) return words;
    return way < 0 ? "← The spool is this way" : "The spool is this way →";
  }
  return friends < ALL ? "The green is back!" : "Wave to your new friends";
}
