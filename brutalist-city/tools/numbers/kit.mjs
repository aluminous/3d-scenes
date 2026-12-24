// Every shape of the modelling kit, once each.
import { Builder, M, FL, trade } from '../../js/builder.js';
import { sitter, leaner, stander, dress, ways } from '../../js/people.js';
import { rng } from '../../js/path.js';
import { chunk } from './chunk.mjs';

export default function* () {
  const b = new Builder(); b.reset(); b.push(3, 1, -2, .7); b.push(1, 0, 4, -.2); b.tone = 77;
  const F = b.frame(-4, 1, 5, 2.5, .5, 9, 11); F.fl = FL.SHELTER; F.hang = true;
  b.r(F, .2, 3, .1, 4, .3, M.BOARD, .37); b.r(F, 0, 9, 0, 8, 0, M.RIB, 1.9, { pw: 3, e: .4, a0: .3, a1: .6, fl: FL.STAGGER }); b.blind(F, 0, 9, -60, 8, 0, M.CAST, -.4); b.blind(F, 0, 9, 0, 8, 0, M.CAST, .4, { pw: 2, ph: 5, fl: 1 }); b.blind(F, 0, 9, 0, 8, 0, M.CAST, .4, { a0: .5 });
  b.hole(F, 1, 3, 1, 4, .6, { su: .1, sb: .2, st: .3, d: .2, head: M.WOOD }); b.window(F, 3, 5, 1, 4, .4, .77, 4, { dark: .3 }); b.window(F, 5, 6, 1, 4, .4, .2, -1); b.glass(F, 0, 1, 0, 1, 0, .5, 2);
  b.box(0, 0, 0, 2, 3, 4, M.CAST, .3); b.box(0, 0, 0, 2, 3, 4, M.CAST, .3, { mask: 21, t: .5, b: .1, ab: .4, pw: 2, top: M.PEBBLE, bot: M.SOFFIT });
  const P = b.circle(1, 2, 3, 11), Q = P.map(p => [p[0] * 1.3, p[1] * 1.2]);
  b.loft(P, 0, P, 4, M.BOARD, .6, { sm: 1, pw: 5 }); b.loft(P, 0, Q, 4, M.BOARD, .6, { top: 6, hang: 1, fl: 2, a0: .3 }); b.loft(P, 0, Q, 4, M.BOARD, .6, { open: 1, skip: i => i % 3 === 1, pw: 2, ph: 7, e0: .1 }); b.loft(P, 0, Q, 4, M.BOARD, .6, { sm: 1 });
  b.cap(P, 4, true, M.PEBBLE, .1); b.cap(Q, 4, false, M.WATER, .1, .6, 0); b.stick(0, 0, 0, 1, 2, 3, .1, .2, M.BARK); b.stick(0, 0, 0, 0, 2, 0, .1, .2, M.LEAF, 5); b.rail(0, 0, 9, 3, 1);
  b.light(1, 2, 3, [4, 5, 6], 7, 2); b.prop(5, 1, 2, 3, .4, 1.2, .3, .9); b.way(1, [1, 2, 3], [4, 5, 6], 1.2, 9, .3);
  b.bake = (x, y, z, nx, ny, nz, i) => [i ? .3 : Math.abs(nx) * .5 + .1, y * .05]; b.row = [[1, 2], [3, 4], [5, 6], [.1, -.1]]; b.r(F, 0, 1, 0, 1, 0, M.FLOOR, .5); b.row = null; b.glass(F, 0, 1, 0, 1, 0, .5, 2);
  const R = rng(9); for (let i = 0; i < 40; i++) { sitter(b, R, i, 0, 1, .3, { table: i % 2 }); leaner(b, R, i, 0, 2, .3); stander(b, R, i, 0, 3, .3, i % 3 ? undefined : i % 6); }
  b.pop(); b.pop(); b.box(0, 0, 0, 1, 1, 1, M.ROOF, .2); b.box(0, 0, 0, 1, 1, 1, M.CAST, .2); yield* chunk('all', b.done());
  const who = []; for (let i = 0; i < 400; i++) { const r = R(), q = R(); who.push(...dress(r, q, i % 4 === 1, i % 5 === 1), ...ways(i % 12, q), trade(i % 6, r, i)); } yield ['who', who];
}
