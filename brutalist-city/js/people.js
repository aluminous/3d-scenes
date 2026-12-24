// Who is about: how the twelve figures of body.js dress for the weather, how they walk, what they
// carry. Kept apart from the modelling so that the city can place people without building them.
import { CLIP } from './gait.js';

const HAVES = ['briefcase', 'shopper', 'tote', 'pack', 'brolly', 'phone', 'cup'];
export const ITEM = Object.fromEntries(HAVES.map((n, i) => [n, 1 << i])), FIGURES = 12;
// how far away each level of detail lasts, in metres; figures first, then what they carry
export const FOLK = [...Array.from({ length: FIGURES }, () => ({ reach: [9.5, 31, 62, 190] })), ...HAVES.map(n => ({ reach: n === 'phone' || n === 'cup' ? [8, 20, 40] : [9, 34, n === 'brolly' ? 190 : 120] }))];
const I = ITEM, C = CLIP;
// for each figure, ways to go about: likelihood, clip, things carried
const WAYS = [
  [[4, C.carry, I.briefcase], [3, C.walk, 0], [1, C.phone, I.phone], [2, C.brisk, 0], [1, C.pockets, 0]],   // suit
  [[5, C.strap, I.tote], [3, C.walk, 0], [2, C.pockets, 0]],                                                // coat and scarf
  [[3, C.pockets, I.pack], [3, C.phone, I.phone], [3, C.walk, I.pack], [1, C.pockets, 0]],                  // hooded top
  [[4, C.easy, 0], [4, C.strap, I.tote], [1, C.phone, I.phone]],                                            // dress
  [[4, C.walk, 0], [3, C.easy, I.pack], [2, C.phone, I.phone]],                                             // T-shirt
  [[4, C.easy, 0], [3, C.strap, I.tote], [2, C.carry, I.shopper]],                                          // knitted jumper
  [[1, C.old, 0]],                                                                                          // elderly, in a cap
  [[3, C.walk, 0], [3, C.pockets, 0], [3, C.carry, I.shopper], [2, C.walk, I.pack]],                        // quilted jacket
  [[4, C.walk, 0], [3, C.carry, I.briefcase], [2, C.pockets, 0], [1, C.phone, I.phone]],                    // rolled sleeves
  [[3, C.easy, 0], [4, C.strap, I.tote], [2, C.carry, I.briefcase], [1, C.brisk, 0]],                       // skirt and jacket
  [[4, C.walk, 0], [3, C.pockets, 0], [3, C.carry, I.briefcase]],                                           // trench coat
  [[4, C.easy, 0], [3, C.strap, I.tote], [3, C.carry, I.shopper]],                                          // loose trousers
];
// who comes out: in fair weather, and when it is cold or wet
const FAIR = [0, 0, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 8, 8, 9, 9, 10, 11, 11, 7], COLD = [0, 1, 1, 1, 2, 2, 5, 6, 7, 7, 7, 10, 10, 10, 9];
const pick = (a, r) => a[Math.min(a.length - 1, r * a.length | 0)];
// how somebody of that figure goes about in the dry. q: a random number. Returns [clip, things]
export function ways(who, q) { const W = WAYS[who]; let n = 0; for (const w of W) n += w[0]; let k = (q * 7.31 % 1) * n; for (const w of W) if ((k -= w[0]) <= 0) return [w[1], w[2]]; return [C.walk, 0]; }
// r, q: two random numbers. Returns [figure, clip, things]
export function dress(r, q, wet, cold) { const who = pick(cold || wet ? COLD : FAIR, r); return [who, ...(wet && q < .82 ? [C.brolly, I.brolly] : ways(who, q))]; }
const STAND = [[C.stand, 0], [C.wait, 0], [C.talk, 0], [C.listen, 0], [C.sip, I.cup], [C.read, I.phone]];
// people who stay where they are: put down by the city as it is built. Each takes two numbers from R
export function sitter(b, R, x, y, z, yaw, o = {}) { const r = R(), s = R(), who = pick(FAIR, r), long = who === 1 || who === 3 || who === 9 || who === 10, c = o.table ? (s < .6 || long ? C.table : C.cross) : s < .42 ? C.sit : s < .74 ? (long ? C.sit : C.cross) : C.lean; b.person(who, c, 0, x, y, z, yaw, .96 + .07 * (r * 97 % 1), s, 0); }
export function leaner(b, R, x, y, z, yaw) { const r = R(), s = R(); b.person(pick(FAIR, r), C.rest, 0, x, y, z, yaw, .97 + .06 * (r * 97 % 1), s, 0); }
export function stander(b, R, x, y, z, yaw, how) { const r = R(), s = R(), [c, i] = how != null ? STAND[how] : pick(STAND, R()); b.person(pick(FAIR, r), c, i, x, y, z, yaw, .95 + .09 * (r * 97 % 1), s, 0); }
