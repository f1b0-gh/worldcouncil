// Project sites have a base path. The default build also runs from file://.
const base = import.meta.env.BASE_URL;
export const hosted = base !== "/";

export function gameLinks(prefix = "") {
  const root = hosted ? base : prefix;
  return {
    world: hosted ? root : root + "world/index.html",
    delta: root + (hosted ? "delta/" : "index.html"),
    ecodyco: root + (hosted ? "ecodyco/" : "ecodyco/index.html"),
    heatwave: root + (hosted ? "experiments/heatwave/" : "experiments/heatwave/index.html"),
  };
}
