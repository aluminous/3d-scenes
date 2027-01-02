# Rolling dunes: plan

A sea of sand from the great dune on the horizon down to single grains, in clean air or dust, by day and by moonlight. A Rust core on wgpu, a web page and a live wallpaper, like the scenes next door.

Three things were tried out before writing this, because the scene fails if they do: whether a short simulation grows believable dunes, what color measured dust gives the sky, and whether sand holds up at arm's length without any grains as geometry. The scripts and pictures are in `study/`. They run on the processor and are throwaway.

**The scene is built now.** Where it departs from this plan, the text says so in a line that begins with *As built*. What has been checked and what has not: `PROGRESS.md`.

![Four test pictures: wide, blowing sand, ripples, grains](study/four-shots.jpg)

*Shape, light and sky come from the simulations below. Not finished work: the sand in the air (top right) lies on the slope like fur, and the pale line on the crests is a fault of the test renderer.*

## 1. The idea in five sentences

1. **Dunes, ripples and grains are three separate problems**, each simulated or drawn at its own size, and handed over by how much ground a pixel covers.
2. **The dunes are grown by a wind simulation while building the scene, not on the phone.** Real dunes move meters a year, so on screen they stand still.
3. **What moves is what moves in life:** streamers over the ground, smoke off the crests, small avalanches, creeping ripples, dust in the air. All of it follows one wind.
4. **The sky is computed from measured desert dust**, and the same dust lights the sand, hazes the distance and glows in the plumes.
5. **Nearly everything stands still between two frames**, so shadows, sky and light are worked out rarely, and a frame is little more than ground, blown sand and film look.

## 2. What the study found

### Dunes: one simulation makes all the types

![Four kinds of dune from one simulation](study/dune-types.jpg)

*From above, each 512 m across. One wind with much sand: transverse. One wind with little: barchans, some joined. Two winds in turn: linear. Three winds in turn: a star-dune network.*

Only the wind and the amount of sand differ. The model, per step:

1. Wind stress over the relief: a Fourier transform that speeds the wind up toward the crest (Jackson and Hunt; as in the dune model of Kroy, Sauermann and Herrmann).
2. An air pocket behind each brink, bounded by a line falling 14°, where no sand moves.
3. Sand flux that needs some meters to reach its full load, picks up where the wind speeds up and drops where it slows.
4. Avalanches wherever a slope passes 34°, until it is back near 32°.

Learned on the way, to carry into the port:

- **Sand must also creep sideways down a slope.** Without it, the field falls apart into streaks along the wind.
- **Creep has a stability limit:** time step × creep × flux / cell² has to stay below about 0.2, or slopes get a checkerboard.
- **Avalanches need many rounds at the end.** Eight a step left slopes of 45°; 250 at the end brought all four fields to 33 to 35°.
- **The wind should sway a little.** A perfectly steady one leaves small steps near the crests; one that swings by 30 to 40° to either side gives clean, S-shaped crests.
- 2000 steps at 256² took about a minute on one processor core. That is why it runs when building, not when loading.
- A finished landscape of 1024² compresses to 350 to 500 KB, one of 512² to 130 to 200 KB.

*As built:* one wind and one start give dunes of one size. A sea of sand has old ones and young ones, so the great one grows in two generations, by the same rules. First giants, on a coarse grid, under winds that come from three sides in turn, and with more sand in some places than in others. Then, for a far shorter time, the wind that blows today: smaller dunes form on the backs of the giants and in the hollows between them, and run along. If 20 m³ of sand a year pass over each meter across the wind, the first takes about 3500 years and the second about 200. The highest crest now lies 280 m above the deepest hollow. Within 200 m the land rises by some 40 m in most places, by about 10 m where it is quietest, and by 100 m and more where it is wildest. How large dunes get is a matter of age and sand here. Whether the height of the lower air also sets a limit, as Andreotti and others found in 2009, is disputed (Gunn and others 2022).

*As built:* **small dunes ride on the large ones.** Measured against real sand seas, the giants came out right at every size from 64 m to 4 km, but between 16 and 64 m from one dune to the next the land was three to six times too smooth. Real wind is full of sand after a meter or two, so waves of some 20 m form on the back of each great dune. Here it takes 5 m, and the points of the land are 8 m apart. So small dunes are laid over the sand after laser scans of two dune fields, and then the wind goes over them. What was measured, and what others found: [`study/heights.md`](study/heights.md).

*As built:* **what lies below the sand.** Sand seas fill basins, so in most places the floor lies deep and no rock looks out. But through each land runs what is left of a tableland of layered sandstone. In Wadi Rum it went like this (Migoń and Goudie 2014): joints cut a table of rock into pieces, water and wind widened them into clefts and corridors, and what stands today are mountains, some tens to some hundreds of meters high, in a plain that sand has covered. The Acacus at the edge of the Sahara is such a massif too: in the west it ends in a high scarp, in the east it goes under below the ridges of a sand sea.

Here the same comes about by rule:

- Two sets of joints cut the table into pieces about as wide as they are high. The farther a piece lies from the middle line of the table, the longer the weather has been at it. Along that line the pieces stand close together, as one wall with gaps in it; farther out they are mesas, then towers that stand alone, and then there are none. Two of three still have their full height, the others end at the top of a lower layer.
- The ground on which all of this stands rises and falls along the way. So here a wall stands in the open, with a stony plain before its foot, and there only its peaks look out of the sand.
- Smaller rocks lie where that ground is close to the surface. Where the sand is deep there are none.
- The wind that grows the dunes meets all of it. Air is held up before a wall and stands still behind it, so sand comes to lie some way off a steep foot, climbs up what is less steep, and fills the lee, as in the wind tunnel (Tsoar 1983). Where hard ground lies high there is little sand to build with, and dunes stay low and patchy.

The table is 105 m high in the sand sea and 48 m in the ridges, which is little for Wadi Rum. No source gave numbers for how much is gone at which distance, or how deep the sand lies, so those are set by eye. Before that a plate of rock with a scarp decided where single rocks stood, and still before that chance did: they were small and scattered, and nothing tied them together.

*As built:* the simulation lets sand slide along eight ways only. That gives slip faces flat facets, with a zigzag at their foot and teeth along their edge. Afterwards each edge is made a smooth line, and the sand below it is laid as it lies when it is poured over such an edge: equally steep everywhere, so that a face fans out where its crest bends.

### Color: sand that lies still is red

Seen from above, the sand near Liwa is anything but one color: pale crests, red hollows, grey flats. Three things make it so, and all three are in the scene.

**Red against pale.** Each grain has a thin coat of iron oxide. In hollows, where hardly any sand comes by, it stays on. On the crests sand is on its way all the time, and grains that hit each other lose it. Studies agree that red sand is sand that has lain still for long, or old sand (Simpson and Strzelecki deserts), and that it gets paler downwind (Muleshoe). How much hopping alone takes off is disputed.

*As built:* the simulation that grows the dunes carries the color along. Below lies old sand, which is red. What the wind lifts takes its color with it, mixes with what is under way, and loses redness with every meter. Where it comes down, it covers what lay there. So nobody paints the hollows red: they are what no sand has passed since the dunes grew. The color follows the optics of a thin coat (the logarithm of the red share goes with the square root of how thick it is), and red sand is darker, too, as in the pictures.

| Between the palest and the reddest twentieth of a picture | From above, near Liwa (three pictures) | The scene |
|---|---|---|
| ln(red/green) differs by | about 0.35 | 0.38 in the sand sea, 0.28 in the ridges |
| A quarter, half and three quarters of it lie below, on that scale | 0.19 to 0.24, 0.39 to 0.49, 0.61 to 0.76 | 0.14 to 0.16, 0.31 to 0.35, 0.50 to 0.70 |
| How wide a patch is, against how far apart they are | 0.13 and 0.18, where they come at even distances | 0.17 in the ridges |

Not measured but assumed: how fast sand loses its color. It loses 63 % of its redness on 2000 m of way while the giants grow, and on 400 or 300 m under the young dunes. That is far quicker than in nature, because the dunes here are a few thousand years old, and those near Liwa up to a hundred thousand and more. So the scene says where sand is red, and not after how long.

**Coarse against fine.** On ripples, not on whole dunes. Coarse grains are too heavy to hop. They get pushed up the ripple, stay on its crest, and shield it: 50 to 80 % of the grains there, against 10 to 20 % in the troughs (Sharp 1963). Dark ore, which is heavy, gathers there as well (Assateague), though once the reverse was found (Lake Michigan). So the crests of ripples are darker and grainier now, close to and from afar. Before that they were lighter, which was wrong. Whole dunes are not sorted here, because deserts differ: in the Kalahari crests are coarser than the foot, in the Namib finer.

**Bare ground.** Between the dunes near Liwa the floor looks out: grey, flat, damp mud and salt. The ground water sets how deep the wind can dig, since wet sand does not fly, and salt that is left behind makes a crust. That is why such floors are level, and why they lie right behind slip faces, where the wind has dug before the next dune comes.

*As built:* the setting "Sand". **Deep**, the default, hides the floor everywhere, as before. **Thin** and **Little** raise the ground water to the height that 22 and 45 % of the land lie below, and let the wind blow on. The flats come out where they should, as ovals at the foot of slip faces: 21 and 43 % of the ridges, and 20 % of the sand sea with thin sand. They are grey and mottled, with thin sheets of red sand on them, and close by they break into plates about a meter wide with raised edges.

**What is still missing** if one lays the pictures side by side, and which process it probably is:

- *Whole districts differ.* Over the Rub' al Khali sand turns from pale at the coast of the Gulf to dark red in the east and south. New sand comes in pale, full of shell and lime, and mixes on its way inland with older, red sand. One land is too small for that (it would change by a hundredth), so each new land gets a color of its own instead. See below.
- *Brown, rough floors* in one of the pictures. Probably gravel and coarse sand that stayed when the rest blew away, with large ripples on it. The scene has grey clay, and broken stones before its tableland, but not this.
- *Rows of small dunes on the red sheets.* They are smaller than what the simulation can grow on such a wide land. Those of `riders.rs` come near, but do not stand in rows.
- *Dark dots:* shrubs. No plants grow here.

### Which dunes there are

A new land used to be a star, long ridges or crescents by a throw of dice. Now it is a piece of the Rub' al Khali, chosen as often as that kind takes up space there. Almutlaq and Mulligan (2023) measured long ridges with smaller dunes on them on 42 % of it and simple long ridges on 32 %. For stars, giant crescents and ridges across the wind, 27 % together, they give no shares, so how those are split is a guess.

| | How often | Winds | Sand | Color |
|---|---|---|---|---|
| Long ridges, high (the west) | 42 % | Two, in turn | 38 to 56 m | As the first land |
| Long ridges, low and close (the middle) | 31 % | Two, in turn | 18 to 26 m | As the first land |
| Stars (the south-east) | 10 % | Three, in turn | 42 to 60 m | Darker and redder |
| Giant crescents (the east) | 10 % | One, now and then from the other side | 42 to 60 m | Darker and redder |
| Ridges across the wind (the north-east) | 7 % | One | 24 to 36 m | Paler |

"Sand" is how deep it would lie if it lay flat. The colors are measured on a picture of the whole region from above: ln(red/green) is 0.32 at the Gulf, 0.40 to 0.44 in the west and the middle, 0.55 to 0.59 in the south and east. New lands differ from the first one by just as much; the first one, which stays as it is, stands for the middle.

### Sky: dust alone is beige, not peach

The size and absorption of dust come from sun photometers in Saudi Arabia (Dubovik 2002, Solar Village, 1998 to 2000). Mie scattering from those sizes gives back the measured share of light scattered instead of absorbed: 0.915 at 450 nm and 0.951 at 630 nm, where the measured values are 0.92 at 440 and 0.96 at 670.

What dust does, compared with clean air:

- **The blue goes.** Dust scatters all colors about alike, so the sky turns white, then beige.
- **It eats blue and green.** The iron oxide in it absorbs below about 560 nm. A smooth curve instead of that edge gives a yellow sky; the edge brings it toward peach. It fits all four photos tried (1, 2, 3 and 6) better, though only a little.
- **A white glow sits round the sun.** Large grains throw light forward, blue in the narrowest cone. So the glow is neutral near the sun and warmer further out.
- **The horizon darkens and browns** when the load is heavy, and a low sun fades out before it sets.

Two consequences for the look:

- **The photos are also warm because of the camera.** Their skies fit best with a white balance of 7500 to 8500 K. So the peach is part physics, part film look, and the scene needs both.
- **Thick dust and crisp shadows exclude each other at a low sun.** The table shows direct sunlight against skylight, on a surface facing the sun. Shadows are crisp above about 2 and gone below 0.5.

| Dust (optical depth) | Sun at 3° | 5° | 8° | 12° | 20° | 40° |
|---|---|---|---|---|---|---|
| 0.05 | 2.6 | 4.5 | 6.1 | 6.2 | 7.0 | 7.8 |
| 0.1 | 1.2 | 2.5 | 3.8 | 4.0 | 4.6 | 5.4 |
| 0.2 | 0.3 | 0.9 | 1.8 | 2.1 | 2.6 | 3.3 |
| 0.3 | 0.1 | 0.4 | 1.0 | 1.3 | 1.8 | 2.3 |
| 0.5 | 0 | 0.1 | 0.3 | 0.6 | 1.0 | 1.4 |
| 0.8 | 0 | 0 | 0.1 | 0.2 | 0.5 | 0.8 |

The skies in the photos fit a depth of 0.35 to 1.6, but their shadows need less than 0.2. No single setting gives both. **Rule:** the default dust gets thinner as the sun sinks, so that shadows stay, and the film look supplies the rest of the warmth. The "Dust" setting overrides it, up to a storm with no shadows at all.

*As built:* the sky and the haze take a thicker dust than the light of the sun does, so skies are peachy while shadows stay crisp. That is what the photos show, but no single real load of dust does it. In the true color look the difference is smaller.

### Light that shows the shape of a dune

Around sunset nearly everything in a picture of dunes gets its light from the sky alone. In dust that light comes from all over, and every slope gets about as much as the next one: in the view of "The great dune" at 17:43 almost all of the sand lay between 46 and 52 of 100 in lightness (CIELAB). Where a side got a little more light the sand happened to be redder and darker, and nothing of the shape was left.

More exact light is no help. A reference with 192 rays from each point, to the same sky and to the sand that hides it, came out within one or two steps of the quick formula. Life is as flat as that, for a camera. Eyes settle on the land by itself, though, and painters and photographers treat it apart from the sky.

*As built:* what a slope gets from all over is compared with what flat open ground gets, and counts three times: the ratio is taken to the third power (`relief` in `common.wgsl`). The sky, the sun, its glow and the shadows stay as they are, which more contrast for the whole picture cannot do. Three rules go with it:

- **At dusk the lit sides rise, by day the others sink.** Without the sun a slope with 0.86 of the light of flat ground stays as it is. While the sun shines on the sand that is flat ground itself, or its shadows would fade.
- **Rocks do not count as hollows.** What a rock hides of the sky darkens the sand beside it as before, and not three times, or every stone had a black ring. Rocks get half as much relief, around the light that an upright wall has, and so stay as bright as they were.
- **Grains follow the ground they lie on,** so that nothing changes where one begins to see them.

**Under a high sun or moon** the lamp itself is what makes things flat: at noon a steep side and the one across from it get nearly as much of it. So there its light is treated likewise (`sand_lamp_relief`): how much a slope is turned to the lamp is compared with flat ground, and counts about three and a half times at noon, and a bit over twice at night, where more made the lit sides glow. That fades out as the lamp sinks from 40° to 12°, as shadows take over. By day it is again the sides turned away that sink, as sand at noon is nearly as bright as a picture can be.

**Rocks go by brightness alone.** Sand throws red light up at their shaded sides. Counted several times, color by color, it made them glow red at noon. The sun on them stays as it is, as they show their shape well enough.

### A view worth looking at: sun, shade or gold

*As built:* the scene looks for its views by itself, so it has to know a good one. Whoever writes about photos of dunes begins with the sun: where it stands ["anchors the image"](https://www.photocascadia.com/how-to-photograph-sand-dunes/), crests get the warm light, and what lies behind them the shade. How long the hour is golden depends on whom one asks: from when the sun is [6° below the horizon to 6° above](https://www.timeanddate.com/astronomy/golden-hour.html), or [from 4° below, or up to 10° above](https://en.wikipedia.org/wiki/Golden_hour_(photography)).

So a picture gets four marks from 0 to 1 (`mood.rs`), from the land and the hour alone, before anybody has drawn it. About 85 points of it are looked at, evenly spread:

- **Sun.** It stands in the picture, not too near the edge, and no crest or wall hides it. If a crest cuts it in half, that still counts for much.
- **Glitter.** How much light the faces of the grains throw at the eye, with the same formula as in the shader. That is much where one looks toward a low sun, and almost nothing elsewhere.
- **Shade.** How far light and shade lie apart on the ground, and on the two slopes of each ripple as long as the eye is close enough to see them.
- **Gold.** How much ground the low sun lights, and how much of the glow round it is in the sky. Nothing while it stands higher than 17°, all of it from 7° on, and then less and less until it is 6° below the horizon. A strip of glow over a dark crest is enough.

One of them makes a good picture, and more of them a better one. So what is missing is multiplied: 1 − (1 − 0.6 sun) (1 − 0.4 glitter) (1 − 0.7 shade) (1 − 0.5 gold). At night the moon does what the sun did, as soon as the sky is dark enough for it.

These four numbers were chosen by eye, and how far one may trust the marks was measured: on 336 pictures of flights that were drawn for it. Within one of them the spots that count as bright are the bright ones (r = 0.70 for the middle one), and pictures that should have more contrast do (r = 0.55 and 0.71 in two sets). In 41 of the newer set the sun is drawn, and in just these it counts. To look at a picture takes 0.15 ms, and 0.09 ms more for each light it could stand in, so a flight or a place can be chosen from hundreds.

The marks know nothing of what a picture is about. Left alone, they turned "Crescent ridges" to a wall of rock with a fine shade and no ridge. So each place says which ways one may turn there.

### Sand up close: works without grains as geometry

The lower two test pictures use the same land. Ripples come from hopping and creeping grains (Nishimori and Ouchi 1993), which gives the forks and wandering lines for free. Single grains are two layers of round bumps placed by a hash in the shader. They blend into plain noise as a pixel grows larger than a grain. The handover works, but leaves a faint smooth band across the last picture, to be removed in milestone 3.

### A new land while somebody waits

*As built:* the same rules now also run on the graphics card. The two lands that the scene starts with were grown on the processor, step by step; later the tableland was set into them, and the wind on the graphics card went over them once more. A new one is made from a number while the visitor watches it from above: first the giants on a coarse grid, then the dunes of today on a finer one, then the finer squares round each place. That takes three short cuts:

- The wind over a relief is found without a Fourier transform: from pictures of the land at half the size again and again, weighted so that they give the same speed-up over a hill, to a few percent.
- The air pocket behind each edge is not swept row by row. Each step takes the one of the step before and carries it on by eight cells, as dunes hardly change from one step to the next.
- Sand slides over long ways first, 16 cells at a time, then over ever shorter ones, so that even a high slope settles in a few rounds. The slope is taken between four points at a time, so no way down is better than another. Points that are high and low by turns have no slope there: they are leveled by themselves.

The places are found by comparing. Of each place on the first land the scene knows how the ground rises and falls round about, near and far, and most of all where one looks. On the new land it takes the spot that is most like that. For "The great dune" that was not enough. The dune is only a few of the points that are compared, and on five new lands the best spot by them showed none, just a skyline 1.0 to 2.4° above the eye. On the first land it is 6.3°. So for this place the scene looks for the right skyline first, 60° of it, from spots 64 m apart and in every direction, as such a dune is as good from any side. Then it compares the ground round the best 300 of them. The view turns to the dune, and the sun with it. On the same five lands it finds dunes of 4.2 to 5.7° like that, whose flanks fall off on both sides.

Among rocks that does not work, as no two walls are alike. For "Fallen rocks" and "View from the rocks" the scene tries many spots and judges what a picture from there would be made of: for the one a wall that the sun reaches, with blocks before it in the sand; for the other firm rock under one's feet, crags to both sides, and dunes far below between them. It does so roughly for all of the land, and then exactly for the best few, whose walls are really made for that.

### Land without an end

*As built:* "Endless flight" is a row of flights of 40 to 60 seconds each, with a moment of dark between them. It was one flight at one height at first, over land that was exchanged ahead of the viewer. That went on for ever and looked the same for ever.

- **Fourteen kinds.** Over the sand sea: far over the dunes, down from 13 m to a single grain, from a grain up again, low over the ripples, along a crest, and over a crest from behind. Among smaller rocks: between them, round one of them, and high over rows of crescents. And at the tableland, where one kind of land goes over into the next: up the sand and through a gap between two walls, along a wall, low over deep sand toward one and up over its top, from the stony plain into the dunes, and high over all of it. What has not been there for longest comes next, but not after one that shows much the same: near and wide take turns.
- **Where.** On a land the scene looks for crests that stand free, so that light reaches both of their sides, for groups of rocks, and for stretches of the tableland where walls, sand and bare ground meet. Each flight begins and ends near one of those.
- **Which way.** Of each kind 160 ways are tried out on the heights of the land. A way is bad if ground stands before the eye, if the eye has to rise and fall or turn fast, if it comes close to rock, or if there is nothing to see: rocks have to be in view and not behind a dune, and whoever flies far has to see far. The best one is taken.
- **How fast, and how high.** Wide flights go like an airplane: straight on, at one height above the sea, so that crests come nearer, pass below and the land falls away behind them. One looks out of the front, the side or the floor, and the view turns by 7 degrees at most. They take 34 to 46 seconds. The speed comes from the height, about 1.5 · h^0.6 m/s: a small drone 20 m up goes at 9 m/s, a slow airplane 200 m up at 36. In proportion that is quicker near the ground, where one expects it, and calm everywhere. A flight round something keeps its height, too, and one down to the grains sinks as from a crane. Only what is close, such as ripples, a crest or rocks, is followed up and down.
- **In which light.** The marks of section 2 settle that. For each of the best ways the scene tries 23 places for the sun, from ahead to behind, looks at a picture every five seconds, and takes the way and the light that are worth most together. If the sun stands ahead, the camera looks up as far as it has to so that all of it is in the picture, also in a wide one. That alone would send nearly every flight toward the sun. So each light is worth more the longer it has not been there: of 160 flights in a row 74 go toward the sun, 44 across and 42 away from it, and only three times does the same light come twice in a row. Their pictures are worth 0.81 on the whole. If the lights simply took turns it would be 0.77. The hour stays what it is; only the sky turns, and that while it is dark.
- **Other land.** While one flies, the finer squares round the next site are grown: 2 m, 0.5 m and 0.25 m a cell in the sand sea, 0.5 m in the ridges. The wind goes over them for some milliseconds with each picture, and the rest is cut into pieces of a fraction of a millisecond. One comes to the tableland in the ridges, crests in the sand sea, the tableland there, smaller rocks in the ridges, crests again, and then it begins anew elsewhere. If the next one is not ready after two flights, there is a third one over the same land, from another way and in another light.

## 3. Sand at every distance

What decides is how much ground one pixel covers:

| A pixel covers | What is drawn | How |
|---|---|---|
| over 3 cm (wide shots) | Dune shape. Ripples only change how the slope shines | Ripple slopes stored as average and spread, so they turn into a direction-dependent roughness and never shimmer. From three pixels a ripple down to two they fade into that |
| 0.3 mm to 3 cm (standing) | Ripples as real relief with their own shadows | Height map from the ripple simulation, moved by the mesh nearby, by normals further off |
| | Grains as fine speckle | Noise whose contrast falls with the square root of the number of grains in the pixel, as an average of real grains would |
| | A rare glint | The number of mirror-like faces per pixel, by chance (Deliot and Belcour 2023). Sparse: sand is not glitter |
| under 0.3 mm (lying down) | Single grains, 0.2 to 0.3 mm | Hashed bumps, each with a color: amber quartz, clear quartz, a few dark minerals. Light shines through the clear ones |

*As built:* grains are not round. Each has twelve flat faces, on some worn down, and their edges are a little soft. A heap of them, poured by the processor, is drawn once from above and laid out over the ground. The shader looks into it as into a relief, and gives every grain its own color, tilt and polish, so that one does not see the heap again. A face is a mirror: where it throws the sun at the eye it flashes, so different grains light up as one moves. Farther away, where faces get smaller than a pixel, glints are scattered by chance, of about one grain in a hundred where the angle is best, most of them faint and a few brilliant. All in all they send as much light as the faces would, until it is more than film can hold.

*As built:* **what the sand consists of** follows measurements now. The first heap was too even: all grains within a third of a phi (a factor of 1.26) of 0.35 mm, which would be sand sorted better than nearly any dune. What the sources say:

| | In dunes | In the heap |
|---|---|---|
| Size, by weight | On average 0.16 to 0.30 mm; 0.23 mm in the Kalahari | Half is finer than 0.27 mm |
| How much sizes differ | 0.35 to 0.7 phi, "well" to "moderately well sorted" (Kalahari, Mexico) | 0.49 phi: two thirds of the weight lie within a factor of 1.4 of the middle |
| Smaller pieces | Yes. Grains chip when they hit each other, and fines under 0.125 mm lie in the gaps | One grain in eight is a chip of 0.07 to 0.13 mm. All fines together are 2 % of the weight |
| Dust | Under 0.02 mm hardly any lies loose: the wind takes it away, or it sticks to larger grains as a coat (Kok and others 2012) | None loose. The coats of iron give the grains their color |
| Large grains | Over 0.5 mm the wind only rolls them | Few, the largest about 0.65 mm |
| Shape | Most have worn corners but are not round, fewer than one in twelve is really round (Goudie and Watson 1981); small ones are sharper | The larger, the more worn; chips are flakes and splinters |
| Stuff | Quartz: 33 of 44 samples from the Sahara hold hardly anything else, and mica, ore and bits of rock together stay under 2 % (Pastore and others 2021) | Quartz: coated with iron, clear or milky. One grain in a hundred is dark ore |
| Ore | Heavier, so its grains lie next to quartz about twice their size | Half as large as the quartz |

Counted one by one, the middling grain is only 0.19 mm wide, because it takes many small ones to weigh as much as a large one. The grains that hop follow the same sizes, as they do in life. How high the eye is at "Grains" follows from how large they get in the picture: the longer side of the picture shows 26.5 mm of sand at its lower edge. That is about 3 cm up in a tall picture and half of that in a wide one. Closer than that they look like pebbles.

*As built:* on ripples the heap is laid out twice, once 1.7 times as large. Chance decides grain by grain which of the two one sees: on a crest 68 of 100 are coarse, in a trough 10. A few more dark grains of ore lie on the crests. From afar, where no grain can be seen, crests get darker by a tenth instead.

*As built:* grains in the air are the same crystals, each traced through by itself: light is bent where it enters and leaves, and every face flashes as it comes round. Real ones start at about 50°, come down at about 14° and turn several hundred times a second (White and Schulz 1977), far too fast to see. The closer the eye is to the sand, the slower time goes for them, as in the films that show how sand moves.

**How sand takes light**, at all distances: a rough diffuse surface that stays bright at its edges, some light let through toward a low sun, and light bounced from slope to slope. The last makes hollows glow orange, and is most of what separates sand from clay.

## 4. What moves

One wind blows over all of the land, but no two spots get the same of it: dunes speed it up and shelter from it, and gusts cross the land.

| | In nature | In the scene |
|---|---|---|
| Streamers | About 0.2 m wide and 1 m apart, whatever the wind (Baas and Sherman 2005), and often over 50 m long (Sherman 2013) | A layer in the ground shader that flows along the baked wind, only where the stress passes the threshold |
| Smoking crests | Sand shoots off the brink, over the air pocket, and rains onto the slip face | See below |
| Avalanches | Start at about 34°, stop at 32°; most often while the wind is rising (Pelletier 2015) | A small simulated patch on a slip face in view: a rolling and a resting layer. Tongues stay visible until the wind smooths them |
| Ripples | Height about 4 % of their spacing; spacing and speed grow with the wind above a threshold of 0.22 m/s shear velocity (Andreotti 2006) | The ripple simulation runs on a patch round the viewer in close places, every few frames |
| Dust | Rises with the wind and stays for hours | How dusty the sky is, is a setting. The low dust in the hollows follows the gusts |
| Dunes | Meters a year | Still |

**Smoking crests are the hardest part of the look.** The test shows what not to do. The plan:

- The boundary of the air pocket, which the simulation already has, is the path of the plume. It leaves the brink level, falls slowly and spreads.
- The amount comes from the flux at the brink, in pulses with the gusts, and thins with distance. In the test it was the same everywhere, which looks like fur.
- It has to stand in the dune's shadow until it rises above the shadow line. The glowing edge against a dark slope in the photos is exactly that, and the test left it out.
- Drawn as a thin layer at half or quarter resolution, marched only between the ground and the top of the plume.

*As built:* the air behind a crest is simulated. Where the wind lets go of the edge, a thin sheet of turning air forms and rolls up into eddies, which catch and swallow each other and so grow with their way. A row of small eddies, 96 at most, each carried along by all the others, stands for that sheet, in eight upright slices that know nothing of each other. The graphics card works out how fast the air is everywhere in them, and lets it carry sand, which sinks soon, and dust, which hardly does. The slices stand side by side along every crest in view, at different sizes, and a look goes through them in steps, at half resolution. So the dust curls, thins out and is torn apart, and no two clouds go at the same pace. Before that there were ribbons with noise flying along them: all at one pace, and in even bands.

*As built:* the streamers on the ground are simulated too, on a piece of 32 × 16 m that goes round at its edges and moves with the wind near the ground. Here and there fast air comes down and lifts sand. The air carries it along, small eddies draw it out into threads that part and join, and after two seconds or so it is down again. They come out 0.3 m wide and 1 m apart, which is close to what was measured, but up to 5 m long and not 50. The piece is laid over all of the land, bent, and in two sizes. One sees it as a low layer: threads from above, a veil along the ground, where a look goes through many of them. What arrives at a crest is what the air behind it carries off, so both belong together. Before that the streamers were stretched noise, which lay on the ground in straight, even strips.

*As built:* **the wind is not the same everywhere, nor from one minute to the next.** Two things make it so.

- *The land.* Air is squeezed over a dune and goes faster there; before its foot and behind its edge it is slow. `speeds.rs` works that out for every square of ground, with the same rule that the wind has that grew the dunes. For a dune of 2 m in Morocco it gives 32 % more and less than the mean, and the fastest wind 3.5 m before the crest; measured were 27 % and 3.2 m (Claudin and others 2013). In the sand sea half of the crests get more than 1.35 times the wind of flat ground, a tenth of them 1.7 times, and the slowest twentieth of the open ground less than half. Small dunes in the lee of large ones hardly smoke.
- *Gusts.* Four patterns cross the land with the wind: spells of 16 km, which take minutes to pass, large gusts of 2 km with a steep front, and on them smaller ones of 500 and 130 m. Their strengths are chosen so that at one spot the wind does what Stout and Zobeck (1997) measured in a storm. In an hour it varies by 17 % (measured: 15 to 17 %), within five minutes by 14 % (11 to 16 %), the strongest second has 1.54 times the mean wind (1.54 to 1.65), the weakest 0.47 (0.55 to 0.62). With the thresholds of that storm sand would move 31 and 11 % of the time in two of its hours; measured were 26 and 6 %. Nothing was fitted to that. The gusts before this round had no lulls of some minutes at all. So a wide view holds gusts and lulls at once, and some crests smoke while others rest.

Sand flies where both together lift the wind over a threshold, and above that soon much more of it. With the setting at half, flat ground stays a little below the threshold and only gusts lift sand there, while high crests blow most of the time. The streamers on the ground, the dust off the crests, the hopping grains and the low dust in the hollows all follow the same wind. That low dust lies as deep as the hollows of the land in view are, and gets thicker and thinner as gusts pass.

What is assumed: half the setting is about 7 m/s ten meters above the ground, all of it 14. The sizes of the gusts come from what others found over deserts, large ones of some hundred meters and very large ones of a kilometer and more, not from one measurement. The wind has one direction everywhere, though giant dunes turn a weak wind at night by over 50° (Gadal and others 2022). And it does not follow the hour, because the sources do not agree: strongest by day in Iraq, at night in Kuwait, twice a day at the edge of the Empty Quarter. Air above the desert that turns in long rolls, dust devils and dust fronts are missing.

*As built:* avalanches are simulated at "Slip face", on a stretch 40 m along the edge and 28 m down, in squares of 6 cm. There is the sand at rest and a layer that runs over it, an idea of Bouchaud and others (1994). The wind lets sand fall right behind the edge, now here and now there, 9 to 20 cm of it in a few seconds. When it lies too steep, a layer some centimeters thick breaks loose, takes sand along where the slope is steep, piles up at its front and along its sides, and comes to rest farther down. What leaves one square comes to the next, so no sand appears or vanishes while it slides; only the wind brings some, and slowly smooths old traces. How thick and how fast real ones are stood in no source that could be read, so those numbers are set by eye; the fastest run at 1 m/s. On all other slip faces the marks of old slides are only drawn: stripes that run straight down, a pattern of its own for each of forty ways, here strong and there almost gone. Ripples creep along as a whole instead of being simulated.

## 5. Places

Composed for a tall screen first: a calm sky in the upper third for clock and icons, the subject below the middle.

| | Place | After | Shows |
|---|---|---|---|
| Wide | **The great dune** | photos 2, 5 | A star dune with a lit and a dark side, smaller dunes before it |
| Wide | **Sun over the erg** | photo 1 | Crest behind crest into the haze, the sun in the picture |
| Wide | **Smoking crests** | photos 8, 9 | Low sun behind blowing sand |
| Wide | **Barchans** | the drawing | Crescents on bare ground, from higher up |
| Middle | **Along the crest** | photo 3 | A sharp brink leading into the picture, ripples at the feet |
| Close | **Ripple field** | photos 4, 6 | Eye at knee height, ripples in the foreground |
| Close | **Slip face** | | Avalanches below a brink |
| Middle | **View from the rocks** | photo 10 | One stands on a cracked slab between two crags, the dunes far below, mesas in the haze |
| Close | **Fallen rocks** | photo 10 | A wall of broken sandstone in a low sun, blocks before it half buried in rippled sand |
| Close | **Grains** | | A finger's breadth above the sand, shallow focus, grains hopping past |
| All | **Endless flight** | | One flight after the other: from 120 m above the dunes to a finger's width above the sand, along crests and past rocks, toward the sun, across and away from it |

*As built:* **the camera can move by itself**, through one place or from one to the next. At the first four places it flies: two or three shots each, 32 to 40 seconds long, straight on at one height, 4 m above a crest at 4 m/s up to 200 m above the land at 45 m/s. A shot is given by where it passes in its middle, where it goes and looks, and how far it stays above the highest ground on its way; height and speed come from the land that is there, so it works on a new land as well. Between two shots there is a cut in the dark. The other places are close to the ground: there it takes slow round trips of some meters, on a smooth curve through a few points, so that near sand slides against far dunes, and what one looks at stays in the middle. A finger stops it.

*As built:* **how rock breaks.** Rocks were heaps with noise on them, smooth and all alike. Now they come about as real ones do, in this order:

1. Sandstone lies in layers, from a hand to some meters thick, a little tilted. Some packs of layers are hard and stand as cliffs, others crumble into slopes.
2. Joints cut it nearly at right angles to the layers. Their distance follows the thickness of the layer, about 0.8 of it, with much chance in it. Younger joints end at older ones, so no grid comes out, and some run through several layers.
3. Where many joints meet, water and wind have taken blocks out. What lost its hold has fallen, leans or slid a little, and the smaller pieces lie at the foot, half in the sand: many small ones and few large ones.
4. Each face breaks on: pieces come off it one after the other, down to the grain. A chip has a face of its own, and between two of them there is a step.
5. What has stood still for long carries desert varnish, a brown to black skin of iron and manganese about a thousandth of a millimeter thick. It is missing where rock broke not long ago, and in the lowest meter, where sand flies against it.

Every rock, joint and chip is thrown by itself. No picture of rock is laid out again, so nothing repeats. From near by a rock consists of up to some thousand blocks, whose edges are cut up finely enough to be ragged. Farther away it is broken into fewer and larger ones.

*As built:* **what a wall looks like.** The pieces of the tableland are too large to be heaps of blocks. Each is one surface without a hole: all points that are as far behind the joints around the piece as the weather has got there.

- All pieces of a land share their layers. The lowest is about half of the height and stands as a wall. Thin ones above it crumble into a slope, which leaves a ledge between two cliffs. Then come thick ones again, and pale ones at the top, which wear into domes. In the thick ones joints cut columns that bulge out between them.
- What little is left of a layer stands no higher than it can: the narrower it is, the lower, and it gets narrower toward its top. How high exactly is thrown for each place, up to two and a half times as high in one as in another. So there are needles, but few, and beside them stumps. Before, posts as high as the whole layer were left at the two ends of a low wall, like chimneys on a roof.
- The layers lie nearly level, as they do there. In the south of Jordan they dip by about 2° to the east, because the whole tableland has been tilted; those of the Tassili n'Ajjer sink as gently to the northeast. Layers stand steep only where rock has been folded, and nobody sees folds at Wadi Rum. Here each piece leans by itself, half of them by less than about 1°, none by more than 3°.
- Inside the layers there are slanted stripes, the lee sides of underwater dunes. These wandered down wide, shallow rivers half a billion years ago, and each was cut off by the next one. In Jordan such sets are 1.5 to 3 m thick, and nearly all of them lean north, as the rivers ran. Loose sand cannot lie steeper than some 34°, so the stripes do not either. The shader paints sets of 0.6 to 2.8 m, up to 4 m in pale rock. Seven in ten of them lean by 19 to 31°, most the same way, and in the others the stripes are level.
- Within 85 m of the eye blocks grow out of the wall where its joints lie close together. At first each stood out by its own chance, and a wall looked like books in a shelf. Then the joints were nearly evenly spaced, and it looked like masonry. In life some joints run through many layers, and younger ones between them end there. Some lie close together, and then there is none for a while. A layer wears back as a whole, some farther than others, and so does all rock between two long joints. The blocks at corners fall first, and fresh rock shows only where something has fallen.
- No two joints are parallel. In 14 sets that were measured at outcrops they are off by 3 to 8° in which way they run, half of them by more than 5°, and by 2 to 5° in how steeply they stand. Here it is 5° and 3.5°, less for a wide face than for a narrow one. At first it was not even 2°, and where a wall runs askew to its joints, all its blocks showed the same two faces, one light and one dark, like a patchwork. Such a wall is a row of teeth, and weather takes their corners first. So what shows also turns toward the way the wall runs, by up to three quarters. A face only loses something by that: none stands farther out than its joint was.
- As the eye goes away, each block goes back into the wall by the shortest way, only until nothing of it shows. So none comes out on the other side of a narrow wall.
- Rock parts evenly along its layers and roughly across them. So the top of a layer is smooth, with long joints, thin sheets that have come off, and sand where it lies low, most of it where little of the sky is seen, since there the wind does not get at it. A face that stands upright is all chips and steps. The slab at "View from the rocks" is the top of such a layer.
- Each block that has fallen, and each one that stands out, has dice of its own, thrown by where it is and not in the order in which the wall is made. So nearly all of them are still there when the wall is made anew for an eye that has come nearer.
- Farther away the shader paints joints, blocks and hollows, and leaves them out as soon as a pixel covers more than they do.

Its shadow comes from four pictures of the rocks that the lamp takes, the finest reaches 16 m round somebody who stands there, the widest 6 km. Toward the sun they reach 2.5 times as far, because whoever looks that way sees the shadows themselves and not what throws them. The nearer one is to what throws a shadow, the sharper is its edge. As the eye goes on, each picture is taken anew now and then, but where one hands over to the next goes with the eye all the time, so nobody sees that. For each region of such a picture it is known how far away the first rock in it is, so sand that lies open to the lamp finds that out with one look. When a rock goes over into a finer or coarser form, only that rock is looked at again, and the new picture is taken in the middle of that: before, the shadows were still those of the old form for a while.

*As built:* **walls are ready before one gets there.** To break a large wall as finely as an eye close by needs it takes the processor one or two tenths of a second, the largest even half a second, and that has to go in pieces beside many pictures. In a flight the way is known beforehand. So the scene looks along it, a minute ahead, and writes down which rock will be needed how fine, and from when on. About how much work each of them is is known as well, so it can tell how much has to be done each second to have all of them in time, and it does a quarter more. The old form then goes over into the new one within 0.8 seconds. Where somebody steers by hand nobody knows the way, but for some seconds it will be on and on. So there the scene looks five seconds ahead, as if they went on like that.

Most walls are far away, though, and at first more than half of all this work went into them, for things that nobody sees from there: blocks smaller than a square of their grid, small stones, sand that has come to lie beside them. Now each form makes only what it shows. From afar a point of a wall lies somewhere in some block, and nobody cuts out which. That takes a quarter to a half of the time, so places, new lands and the next flight are there sooner. The outline is as close to that of the next finer form as before.

*As built:* **sand that piles up against rock.** Wind that carries sand loses its strength where rock stands in its way, and drops it there. For each half meter round a rock the scene asks from how many sides, and how closely, rock keeps the wind off:

- In a corner, or between two blocks, it comes from two sides or more: sand fills it up to 2.8 m high. Before a straight wall lies much less, and before an edge that stands out next to nothing.
- Behind each boulder, as the wind goes, a tail runs out: the higher the boulder, the longer.
- Where the wind strikes a boulder that stands alone, it digs a hollow of up to 15 cm.
- What is steeper than sand can lie slides down, so no pile is steeper than 31° on level ground.
- Large blocks were there before the sand, and it buries their feet. Small stones lie on it.

This is a surface as such winds leave it, not a simulation of them. Real winds, above all, turn and come back over years.

Rock also takes from this sand some of the light of the sky. Along each of sixteen ways it counts how steeply one has to look up to see past the rock: of a sky that is equally bright all over, 1/(1 + slope²) is left. Right before a long wall that is half of it. It holds up to 24 m from a wall, and gets less and less toward there; in life a wall 48 m high still takes a tenth from sand that lies 60 m away. Between two walls what each of them leaves is multiplied.

The graphics card has room for the piles of ten rocks. Eight show at once, first of all those that are close by and in the picture: along the flights past rocks, the nearest one in the picture without its pile is then 130 m away. As somebody goes on others take their turn, and each pile takes a second to come or to go: nobody should see sand jump.

Still missing from photo 10: its clouds.

*As built:* bare ground shows only before the tableland, unless one asks for more ("Sand", section 2). There it is hard rock under a pavement of broken stones, dark with varnish, which the wind has left behind: flat pieces with some corners, a few centimeters to half a meter wide, each thrown by itself. Everywhere else hard ground lies 30 m below the hollows, so barchans have nothing to stand on, and their place is now **Crescent ridges**: rows of ridges whose crests wind and join, seen from 66 m up.

*As built:* **each place in its best light.** A place was made for the light of one evening hour, and at all others it was what it was: whoever looked at the wallpaper in the morning saw a flat slope with the sun at their back. Now it goes by the marks of section 2:

- Where the sun stands was chosen again for seven of the ten places, so that their evenings are at their best. Behind "The great dune" it now goes down right over the crest, and it used to be beside the picture. No other way within 36° would make an evening there worth more than 0.02 more, only at "Slip face" 0.06.
- At another hour one stands there and looks another way, if that is worth 0.2 more. On open sand all ways are tried, 15° apart. "The great dune" can be seen from where it is known, a little to the right of that, and from its far side. So the sun comes up and goes down in the picture, and the moon rises in it. In the two hours after sunrise the six places where one may turn are worth 0.81 in a tall picture, and 0.36 as they are known. At noon there is nothing to gain, and nobody turns.
- Often the sun stands right beside a picture, or its edge cuts it. Then one turns up to 6° toward it, and only if that is not enough one looks another way: so the sun sets on the flank of "The great dune", and the top of the dune stays in the picture. At its own hour each place is seen as it is known.
- The scene looks for that when somebody comes to a place, or when the wallpaper is shown again, and never while they look. Whoever has turned by hand is left alone.
- "Another each time" goes to a place that looks good at this hour. What each one is worth is known for every half hour, and it gets 0.06 more for each visit elsewhere, so none is left out.
- A shot from an airplane may be flown from another side, round what it shows, in steps of 30° or so, and then 5 or 10° more if that is better still. The next one is always another shot than the last.
- On a new land the light suits a place from the beginning, as the ground there is like that of the known one. To look for a still better sun was tried: at 30 places on five lands it gained 0.001 on the whole, for 2 s more of waiting, so the scene does not.

**Hours:** noon is pale and flat, so the clock lingers at a low sun. At night the moon is the same sun, far dimmer, in the same dust, with stars that dust swallows toward the horizon.

**On the wallpaper:** `page` and `tilt` move the view a little, so near sand slides against far dunes. A finger draws a furrow that the wind fills again, and sets off an avalanche on a slip face. Settings: place, wind, dust, look (photo or true color).

*As built:* the furrow does not look convincing and is switched off for now. On the web page, and on the scene's own page in the app, hands move the viewer instead, as in every other scene (`../controls`): they turn the view, walk or fly over the sand and come down to it. Two more settings let the camera move and bring another land now and then.

*As built:* the moon first looked like a second sun. A photo exposed for the night blows up the bright dust round the moon into a disc many times its size. No eye sees that, so the brightest dust is held back there, and the moon has a face with its dark seas.

## 6. How a frame is drawn

Within `Limits::downlevel_defaults()`, no optional features.

| Part | How often | Notes |
|---|---|---|
| Sky, light from the sky | When sun or dust have moved enough to see | Twelve wavelengths, not three, stored as colors. Affordable because it is rare |
| Shadows | Same | For every point the height of the horizon toward the sun, in one sweep over the land, by the processor, one square of land a frame. Gives soft edges, and serves ground and plumes alike |
| Ripples, avalanches | Every few frames, close places only | Compute |
| Ground | Every frame | Squares of 16 × 16 cells that get finer toward the viewer and where the land bends, chosen anew for every frame, four samples a pixel for the crests. Three programs: one for sand alone, one for sand that may lie in the shade or the drift of a rock, one where bare ground looks out as well |
| Rock | Every frame. Its shadows only when the lamp or the eye has moved enough | All of it lies in a few large buffers and is drawn in some ten steps, after the ground that is nearer than all of it. Each piece is made anew, finer or coarser, as the eye comes nearer or goes. That goes in small steps beside many pictures, and so does finding out what the lamp sees. Which triangles are in the picture is found out in two halves: for what is near often, and for what is far seldom |
| Blown sand | Every frame, at half or quarter resolution | |
| Film look | Every frame | Exposure, white balance, curve, glow round the sun, grain against banding |

*As built:* little compute: new land is made with it, and it finds out where the grains are that fly close by. The air behind the crests and the sand that slides are worked out by passes that draw into pictures, because phone drivers have more trouble with compute. The air goes on by a step in every frame in which a smoking crest is in view, the sand by 60 steps a second, and only at "Slip face".

*As built:* what changes slowly is worked out seldom. The air before the land is found once for each picture, in one small table by direction and distance, and not for each pixel. How the ripples bend, how high they are, the gusts and the color of the sand are known at the corners of the ground's cells and run from one to the next. Ripples are left out where a pixel covers three of them, and pictures that are drawn larger than they are need one lookup, not eight. Together that takes 10 to 40 % off a frame, most at the wide places. On average a picture is off by 0.1 to 1.6 of 255 from the one before, mostly because other grains glint and dust is blurred a little otherwise; side by side they look the same.

*As built:* the land can be drawn smaller than the picture, and made large again by Snapdragon GSR 2. That method shifts every small picture by another part of a pixel, and gathers what many of them show. It fits this scene, because the ground stands still and nearly all the time goes into it. With it the land is drawn at 0.8 of its usual width and height, and the picture is up to twice as wide and high as that. The sky's dust, flying grains and the film look come after it, so they are never made up from old pictures. It can be switched on and is off at first: phones that can draw every pixel should.

**Land:** the sand sea is 8 km at 8 m a cell and goes round, with squares of 2 km at 2 m, 512 m at 0.5 m and 256 m at 0.25 m where one stands, and two such squares before the star dune. The pan, now a sand sea of ridges, is 2 km at 2 m with two squares of 512 m at 0.5 m, one of them round the rocks. Each finer square is grown on from the wider one, which also tells it how the wind comes in.

**Traps already known:**

- Heights may not be stored in 16-bit floats: at 50 m they step by 3 cm. *As built:* they are in textures of 32-bit floats, where the vertex shader picks them up. Slopes are in a 16-bit one.
- Crests are the first thing one sees, and a 1 m grid makes them jagged. The mesh has to follow the brink line, which the simulation knows.
- Smooth dusty skies show bands in 8 bits, so the last pass needs noise.

**Goal on a phone:** 8 ms a frame at medium detail. That is a goal, not an estimate. For scale: the archipelago takes 19 to 21 ms on an Adreno 830, with clouds that this scene does not have. *As built:* on such a phone "Slip face" took 7.6 ms and "Grains" 16.8 ms, measured before the simulated dust and slides came in (`PROGRESS.md`).

**To reuse:** `tropical-seaside` has a Fourier transform and an atmosphere in WGSL, `windy-hill` and `cube-of-sea` have the wallpaper calls and the picture tools.

## 7. Order of work

Each step ends in pictures to look at. The riskiest come early.

1. **Land.** The simulation in Rust as a tool, two landscapes (star dunes with smaller ones on them, barchans on bare ground). *Done when all four types appear, no slope passes 35°, and no sand is lost or gained.*
2. **Light.** Sky, sun, shadows, haze, film look, on the plain ground. *Done when "The great dune" stands beside photo 2 without looking wrong, and the sky matches `study/sky.py`.*
3. **Sand at every distance.** *Done when one flight from 500 m to 5 cm shows no seam, no shimmer and no repetition.*
4. **Blowing sand.** *Done when "Smoking crests" stands beside photos 8 and 9. If the layer cannot get there or costs over 3 ms on a phone, the fallback is soft sprites sent along the same path.*
5. **Wallpaper.** The three calls, `scene.json`, the adapter, and a first run on a real phone. Early on purpose: speed decides what milestone 6 can afford.
6. **Life and places.** Avalanches, live ripples, touch, all places, night, small outcrops, the web page.

## 8. Decided

1. **The dunes stand still.** No time-lapse.
2. **Both looks,** the photo look by default and true color as a setting.
3. **Rocks far and halfway** first. Rocks to stand beside came later, and then whole walls, with a view from the top.

## 9. The study

Python 3 with numpy, numba, scipy and Pillow. In an empty folder, with the scripts copied in:

```sh
python3 sky.py             # dust from the measurements; writes dust1.npz and dust2.npz (twice the iron)
python3 crisp_shadows.py   # the table in section 2
python3 dune_types.py star 2000 && python3 dune_types.py wandering 2000   # also: transverse, barchan, two_winds
python3 ripples.py
python3 render.py          # the four pictures
```

Assumed, not measured: the color of the sand, the height of the dust layer (2.2 km), twice the iron of Solar Village, and which way and how wide the cameras of the photos looked. The sky fits rest on those, so read them as "about". The script that made the fits is not kept, because it needs the photos.

Photos are numbered in the order they were sent, the drawing of dune types being the seventh.

## Sources

Land:

- USGS, [A study of global sand seas](https://pubs.usgs.gov/pp/1052/report.pdf) and [Saudi Arabia's northern sand seas](https://pubs.usgs.gov/of/1983/0749/report.pdf), and [Erg](https://en.wikipedia.org/wiki/Erg_(landform)): sand seas fill basins
- Migoń and Goudie 2014, [Sandstone geomorphology of South-West Jordan](https://qg.web.amu.edu.pl/qg/archives/2014/QG_33_3_123-130.pdf): how a tableland became the mountains of Wadi Rum, how high they are, which layers they consist of and which way these dip; and Migoń, Goudie, Allison and Rosser 2005, [Footslope ramps there](https://dro.dur.ac.uk/2830) (abstract only)
- The [Acacus](https://asartdata.uniroma1.it/atlas/location/libya/tadrart-acacus) and the [Tadrart Rouge](https://en.wikipedia.org/wiki/Tadrart_Rouge), between Libya and Algeria, where a massif of sandstone meets a sand sea, and [Wadi Rum](https://yichuans.github.io/datasheet/output/site/wadi-rum-protected-area)
- [Scarps in sandstone, their joints and their stumps](https://etheses.durham.ac.uk/id/eprint/4910/1/4910_2379-vol1.PDF), [Rock escarpments, a review](https://ui.adsabs.harvard.edu/abs/2019ESRv..19602890D) (abstract only) and [Scarp retreat](https://en.wikipedia.org/wiki/Scarp_retreat)

Sand:

- Kok, Parteli, Michaels and Karam 2012, [The physics of wind-blown sand and dust](https://arxiv.org/abs/1201.4353): which sizes hop, creep or fly, and where dust sits
- Pastore and others 2021, [Sand of the Sahara](https://discovery.ucl.ac.uk/10125947/1/Sahara.pdf): what 44 samples consist of
- [Grain size of dunes in the southwestern Kalahari](https://www.researchgate.net/publication/250082131_Grain-Size_Characteristics_of_Linear_Dunes_in_the_Southwestern_Kalahari_REPLY), [the same for northwestern Mexico](https://www.researchgate.net/publication/28097467_Grain_size_discrimination_between_sands_of_desert_and_coastal_dunes_from_northwestern_Mexico), and [an overview](https://www.sciencedirect.com/topics/agricultural-and-biological-sciences/dune-sand) (from summaries)
- [Fines between the grains, and how sand makes dust](https://www.sciencedirect.com/science/article/abs/pii/S187596372300037X), and Bullard and others, [Abrasion of dune sand](https://www.researchgate.net/publication/29464175_Aeolian_abrasion_and_modes_of_fine_particle_production_from_natural_red_dune_sands_An_experimental_study) (from summaries)
- Goudie and Watson 1981 on how round desert sand is, [as cited here](https://www.sciencedirect.com/science/article/abs/pii/0037073887900200), and [dunes in Saudi Arabia](https://www.sciencedirect.com/science/article/abs/pii/0037073893900365), where small grains are sharper (from summaries)
- [Which sizes of heavy and light grains settle together](https://www.researchgate.net/publication/248412159_Settling_equivalence_of_detrital_minerals_and_grain-size_dependence_of_sediment_composition) (from a summary)

Color, and what wind sorts:

- White and Bullard 2009, [Abrasion control on dune colour: Muleshoe](https://centaur.reading.ac.uk/4221/): red sand gets paler downwind
- Redness goes with age and with lying still in the [Simpson and Strzelecki deserts](https://www.researchgate.net/publication/241214441), with the mixing of red sand from inland and yellow sand from the coast in the [Namib](https://www.researchgate.net/publication/223731641), and not simply with age in the [Negev](https://www.researchgate.net/publication/241702030) (from summaries)
- El-Sayed 2000 on [where the sand of Liwa comes from](https://www.sciencedirect.com/science/article/abs/pii/S003707380000052X): pale, limy sand from the coast (from a summary), and [how old the dunes of Liwa are](https://gsa.confex.com/gsa/inqu/webprogram/Paper55809.html), with ground water that cemented the floor between them
- Sharp 1963 on coarse grains on the crests of ripples, as cited by [Han and others 2022](https://agupubs.onlinelibrary.wiley.com/doi/full/10.1029/2021JF006448); Tsoar on [how ripples sort sand](https://grf.bgu.ac.il/index.php/GRF/article/download/79/75); Jerolmack and others 2006, [Sorting on ripples at White Sands](https://agupubs.onlinelibrary.wiley.com/doi/10.1029/2005JE002544); Lämmel and others 2018, [Aeolian sand sorting](https://ui.adsabs.harvard.edu/abs/2018NatPh..14..759L); Anderson and Bunas 1993, [Grain size segregation in ripples](https://www.nature.com/articles/365740a0) (from summaries)
- Ore on ripples: on the crests on [Assateague Island](https://peeref.com/works/16521469), the reverse at [Lake Michigan](https://digitalcommons.hope.edu/faculty_publications/545) (from summaries)
- Dunes coarser at the crest in the [Kalahari](https://the-eis.com/elibrary/search/14245), finer in the [Namib](https://archives.datapages.com/data/sepm/journals/v55-58/data/056/056003/0395.htm) (from summaries)
- [A dune field with ground water below it](https://arxiv.org/abs/1109.0278), and McKay and others 2016 on [crusts of salt and gypsum](https://pmc.ncbi.nlm.nih.gov/articles/PMC4794207/)
- Almutlaq and Mulligan 2023, [Dune types of the Rub' al Khali](https://www.mdpi.com/2072-4292/15/19/4653), and NASA, [Linear and star dunes](https://earthobservatory.nasa.gov/images/151503/linear-and-star-dunes)

Rock:

- Loope and Burberry 2018, [Joints in the Navajo Sandstone](https://eas2.unl.edu/~dloope/pdf/LoopeBurberryGeosphere2018.pdf): joints that end at older ones, slabs that break into blocks
- Powell and others 2014, [The Cambrian rocks of Jordan](https://nora.nerc.ac.uk/id/eprint/507989/1/Powell%20Ram%20LV5%20Mar1.pdf): how far the layers around Wadi Rum have been tilted, how thick their slanted beds are, and which way these lean. That there are no folds stands in [a note for the World Heritage list](https://whc.unesco.org/document/167436), and that the layers of the [Tassili n'Ajjer](https://iugs-geoheritage.org/?p=10660) sink to the northeast on its page as a geological site (from summaries)
- [Slanted beds](https://web.mit.edu/oeit/pgt/index-part=0.0.2&img=0.html), and [how steep they can be](https://www.wikiwand.com/en/articles/Crossbed) (from summaries)
- Whitaker and Engelder 2005, [Joints as signs of the stress in which they grew](https://personal.ems.psu.edu/~jte2/references/link143.pdf): how far the joints of a set are from parallel, worked out from the spreads in their table
- [Joint spacing and layer thickness in the Ordos Basin](https://link.springer.com/article/10.1186/s40677-025-00332-w) (from a summary)
- [Joints and the sizes of the blocks below a cliff](https://esurf.copernicus.org/articles/9/1073/2021/)
- Sand beside rock: Tsoar 1983, [Wind tunnel modeling of echo and climbing dunes](https://cris.bgu.ac.il/en/publications/wind-tunnel-modeling-of-echo-and-climbing-dunes-3/) (from a summary), with Tsoar, White and Berman 1996 on [how far before a cliff sand comes to lie](https://research.engineering.ucdavis.edu/wind/wp-content/uploads/sites/17/2014/03/tsoar-white-berman-1996.pdf); Hesp 1981, [The formation of shadow dunes](https://researchnow.flinders.edu.au/en/publications/the-formation-of-shadow-dunes/), and Hesp and Smyth 2017, [Nebkha flow dynamics and shadow dune formation](https://researchnow.flinders.edu.au/en/publications/nebkha-flow-dynamics-and-shadow-dune-formation/) (from summaries). Huang 2023, [Straw checkerboard barriers](https://esurf.copernicus.org/articles/11/167/2023/): between low walls sand gathers along the sides and lies lower in the middle. None of them measured corners between rocks; how high sand lies there is our guess
- [Desert varnish](https://en.wikipedia.org/wiki/Desert_varnish), [mushroom rocks](https://en.wikipedia.org/wiki/Mushroom_rock) and how high sand grinds, and [Tassili n'Ajjer](https://whc.unesco.org/en/list/179), sandstone that joints cut into towers

Wind:

- Stout and Zobeck 1997, [Intermittent saltation](https://www.ars.usda.gov/ARSUserFiles/30960515/Stout_pubs/Stout_1997_SED_Intermittent.pdf): sand that moves in bursts, and how the wind varied in three hours of a storm
- Claudin, Wiggs and Andreotti 2013, [The wind over a dune](https://arxiv.org/abs/1205.4411): how much faster it is on the crest, and where the fastest is
- Gadal and others 2022, [Wind over the giant dunes of the Namib](https://arxiv.org/abs/2208.14232): faster on the slopes that face it, slower behind, and turned aside at night
- [Wind and sand on a long dune](https://www.ipgp.fr/~narteau/papers/P81.pdf): half as fast again on the crest (from a summary)
- Li and others 2021, [Ten years of wind and dust at Qingtu Lake](https://essd.copernicus.org/articles/13/5819/2021/essd-13-5819-2021.html): dust in bursts, and how large the largest gusts are
- [How deep the stirred air is, and the size of gusts](https://acp.copernicus.org/articles/11/6837/2011/acp-11-6837-2011.pdf), and Garcia-Carreras and others 2015, [the same over the Sahara](https://eprints.whiterose.ac.uk/84968/7/jas-d-13-0384.1.pdf) (from summaries)
- When it blows: [the edge of the Empty Quarter](https://www.frontiersin.org/articles/10.3389/fenvs.2022.972380), [Iraq](https://khazna.ku.ac.ae/en/publications/dust-emission-and-transport-over-iraq-associated-with-the-summer-/), [the Shamal](https://earthobservatory.nasa.gov/images/92522) and [Kuwait](https://impacts.ucar.edu/en/publications/climatology-of-wind-variability-for-the-shagaya-region-in-kuwait/) (from summaries)

Light in pictures:

- [How to photograph sand dunes](https://www.photocascadia.com/how-to-photograph-sand-dunes/): the sun first, light on the crests and shade behind them, ripples that lead into the picture, and a low eye
- [Golden hour](https://en.wikipedia.org/wiki/Golden_hour_(photography)), and [the same by other numbers](https://www.timeanddate.com/astronomy/golden-hour.html): how high the sun stands then, how warm its light is, and how long the shadows are
- Sand is named among what glints in [Glints under area lights](https://arxiv.org/pdf/2408.13611v2); the marks use the scene's own formula
- [How cameras are moved by programs](https://arxiv.org/html/2506.00974v1), a survey: ways are scored by what they show and how smooth they are. None was found that asks where the sun stands over a land

The rest:

- Dubovik and others 2002, [Variability of absorption and optical properties of key aerosol types](https://www.cfa.harvard.edu/hitran/HITRAN2012/Aerosols/papers/dubovik_et_al._(2002).pdf): size and absorption of dust, table 1
- Andreotti, Claudin, Pouliquen 2006, [Aeolian sand ripples](https://arxiv.org/abs/cond-mat/0506758)
- Kroy, Sauermann, Herrmann 2002, [Minimal model for sand dunes](https://arxiv.org/abs/cond-mat/0203040) (abstract only)
- Paris and others 2019, [Desertscape simulation](https://hal.archives-ouvertes.fr/hal-02273039v1) (abstract only), and Nilles and others 2024, [the same on a graphics card](https://www.scitepress.org/Papers/2024/123156/123156.pdf)
- Pelletier and others 2015, [Avalanches on slip faces](https://openaccess.city.ac.uk/id/eprint/12538/) (from a summary)
- Baas and Sherman 2005, [Formation and behavior of aeolian streamers](https://earthref.org/ERR/88093) (from a summary)
- Deliot and Belcour 2023, [Glints by counting](https://arxiv.org/abs/2306.05051)
- Andreotti and others 2009, [Giant dunes and the height of the lower air](https://www.nature.com/articles/nature07787.pdf), and Gunn and others 2022, [What sets aeolian dune height?](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9065025/), who find no sign of such a limit
- Schatz and Herrmann, [Flow separation behind dunes](https://arxiv.org/abs/cond-mat/0510212)
- Felzenszwalb and Huttenlocher 2012, Distance transforms of sampled functions: how far it is from each point to the next wall
- Bouchaud, Cates, Prakash and Edwards 1994, [A model for the dynamics of sandpile surfaces](https://jp1.journaldephysique.org/10.1051/jp1:1994195) (abstract only)
- Cornwall and others 2018, [four kinds of grain flow on a slip face](https://pure.ulster.ac.uk/en/publications/morphometric-analysis-of-slipface-processes-of-an-aeolian-dune-im-2/), and Sherman and others 2022, [grain flows on barchans](https://experts.arizona.edu/en/publications/barchan-slipface-grainflows-characteristics-and-kinematics/) (abstracts only)
- Qualcomm, [Snapdragon GSR 2](https://github.com/SnapdragonStudios/snapdragon-gsr), BSD 3-clause license
- White and Schulz 1977, [How hopping grains fly and spin](https://www.cambridge.org/core/product/identifier/S0022112077002183/type/journal_article) (abstract only)
- Hillaire 2020, [Sky and atmosphere](https://diglib.eg.org/handle/10.1111/cgf14050) (abstract only)
