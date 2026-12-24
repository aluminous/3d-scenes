// The four cubes: what each is called, how deep it is, what its ground is like, and who lives there.
//
// base: underside of the block. depth: mean depth, for the waves. tall: how high things rise above the water.
// peak: the highest thing at the far corner, if any. home: where the yacht lies. stuff: what the cut shows, see cutThrough() in shaders.js. hint and about: for the page.

import { LOOKS } from './look.js';
import * as sand from './sand.js';
import * as reef from './reef.js';
import * as deep from './deep.js';
import * as ice from './ice.js';

export const CUBES = [
  {
    id: 'sand', look: LOOKS.sand,
    hint: 'Stir the water, lift the yacht and let go, or drag beside the block to look around.',
    about: 'A cube of sea over a rippled sandbank, with a yacht afloat in it.',
    base: -6.1, depth: 4.6, tall: 1, home: [0.35, 0.7], sea: 0.36, stuff: 0,
    ground: sand.ground, relief: sand.relief,
  },
  {
    id: 'reef', look: LOOKS.reef,
    hint: 'Stir the water and the fish scatter. Lift the yacht, or drag beside the block to look around.',
    about: 'A cube of sea over a coral reef, with fish, a turtle and a yacht.',
    base: -6.1, depth: 4.0, tall: 2, peak: [-3.8, 1.9, -3.8], home: [1.2, 1.2], from: [-1.6, 3.4, 0.67, 0.86, -0.68], sea: 0.24, stuff: 1,
    ground: reef.ground, relief: reef.relief, tint: reef.tint, fill: reef.fill,
  },
  {
    id: 'deep', look: LOOKS.deep,
    hint: 'Tap the whale and it may leap. Stir the water to call the dolphins, or drag beside the block to look around.',
    about: 'A deep cube of open sea, with a humpback whale, dolphins and a yacht.',
    base: -10.2, depth: 8.6, tall: 3, home: [0.2, 0.4], sea: 0.42, stuff: 2,
    ground: deep.ground, relief: deep.relief, tint: deep.tint, fill: deep.fill,
  },
  {
    id: 'ice', look: LOOKS.ice,
    hint: 'Press a floe to tip it, tap the iceberg to break it, or drag beside the block to look around.',
    about: 'A cube of polar sea, with an iceberg, floes, penguins and a yacht.',
    base: -6.1, depth: 4.6, tall: 2, home: [0.0, 1.35], from: [-2.35, 3.75, 0.72, 0.9, -0.78], sea: 0.22, stuff: 3, seam: -2.6,
    ground: ice.ground, relief: ice.relief, tint: ice.tint, fill: ice.fill,
  },
];
