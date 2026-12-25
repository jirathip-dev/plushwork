import { FIRST, type Look, link, picture } from "../../stage/cast/look.ts";

export function poster(look: Look): string {
  return link(look) === link(FIRST) ? "/demos/sewing-table/island.jpg" : picture({ ...look, view: "turn" });
}
