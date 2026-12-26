// The games in the pictures. Their names, covers and stills belong to their owners.
// games/N.webp is the cover, games/N-1.webp the title screen and games/N-2.webp a moment of play.
export const GAMES = 12;
/** These two have no stills. */
const NO_STILLS = [1, 7];
export const STILLS = Array.from({ length: GAMES }, (_, i) => i).filter(i => !NO_STILLS.includes(i)).flatMap(i => [`${i}-1`, `${i}-2`]);

/** Loads one picture, such as "4" or "4-1". */
export async function picture(name) {
  const image = new Image();
  image.src = new URL(`./games/${name}.webp?v=15`, import.meta.url);
  await image.decode();
  return image;
}
