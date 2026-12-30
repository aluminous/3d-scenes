# Rolling dunes: where it stands

Everything in `PLAN.md` is built: the land, the light, sand at every distance, blowing dust, sliding sand, rocks far and near, ten places, night, new lands on request, a flight without an end, the wallpaper and the web page. On the page, and on the scene's page in the app, one can walk and fly about.

The last round was about the wind. It used to be the same everywhere, but for gusts that all came at one short beat. Now each dune gets its own: crests in the sand sea often 1.35 times the wind of flat ground and more, hollows and small dunes in the lee of large ones much less. Gusts are as strong and as long as somebody measured in a storm, from seconds to lulls of some minutes. So in a wide view some crests smoke while others rest, and the low dust in the hollows gets thicker and thinner as gusts pass. The dust off a crest starts softly at the edge now, instead of behind a straight seam, and has no square patches from close by.

The round before was about the color of the sand, after pictures from above. The simulation carries the color along with the sand now: what the wind keeps going is pale, and hollows where nothing moves are red. On ripples the coarse and the dark grains lie on the crests, which used to be lighter than the troughs and are darker now, as in nature. The new setting "Sand" lets grey, flat ground look out between the dunes; by default the sand is as deep as before. And a new land is a piece of the Rub' al Khali: long ridges, stars, giant crescents or ridges across the wind, as often as they are found there, and as red as there. What the pictures show and the scene does not is listed in `PLAN.md`, section 2.

Before that it was about the grains. Close to them the endless flight trembled, because places on the land were known only to half a millimeter, and that is a lot from a centimeter above the sand. Now they are known exactly, for the eye and for the ground under it. The eye also stays a little higher there: 15 to 16 mm instead of 11 to 12. Since then its height follows from how large the grains get in the picture (`lens::over_grains`): at the lower edge the longer side of the picture shows 26.5 mm of sand, tall or wide. That is about 3 cm up in a tall picture, where grains had looked like pebbles, and half of that in a wide one.

Before that it was about two things. **Speed:** a frame takes 10 to 40 % less than before, and side by side the pictures look the same. **Camera:** wide shots are flown like an airplane now, straight on at one height and at a speed that suits it, in the endless flight and at the first four places. They used to go up and down with the ground.

Before that the dunes were brought together with what the other scenes share. Hands mean the same here as there (`../controls`), so there is a thumb stick now, game controllers work, two taps lead to a spot, and Space lets everything stand still. Resolution and frames a second can be chosen on the page and in the app by the same code, and GSR 2 is a switch of the app instead of a setting.

Before that it was about the flight without an end. It was one flight at one height, over land that was exchanged ahead of the viewer. Now it is a row of flights, one after the other: over a crest, down to a single grain, past rocks and round them, along a crest, low over ripples, far over the dunes. Each has the sun ahead, to one side or behind, and the land for the next ones is made meanwhile.

Earlier it was about the land as a whole. A map of the bedrock decides where rocks stand: in company along a worn scarp where it comes up, none where the sand is deep. The wind that grows dunes runs on the graphics card now, so that anybody can have a new land from a number. And the camera can move by itself.

Still earlier, rocks became quicker to draw and let sand pile up in their corners. Then came rock and grains: rocks break along layers and joints now, down to their grain, and there is a place beside them. The sand has the sizes and shapes that were measured in dunes, with small chips in the gaps. Still earlier, trying it on a phone led to dunes of many sizes, dust, streamers and slides that are simulated, gusts, a moon that looks like one, fingers in the app, and GSR 2 as an option.

## On a phone

One phone has run it: Adreno 830, Android 17. **These numbers are nine rounds old**, so without the simulated dust, streamers and slides, without rocks close by, and on smaller land. On a software driver dust and slides take about an eighth of a frame at "Slip face", and the streamers less than a hundredth.

- The app's benchmark, in milliseconds a frame, as fast as it can. 33 are enough for 30 frames a second, 17 for 60:

  | | Low, 411 × 960 | Medium, 617 × 1440 | High, 905 × 2112 | Processor | Ready in |
  |---|---|---|---|---|---|
  | Slip face | 4.0 | 7.6 | 11.0 | 0.7 to 1.4 | 1.3 s |
  | Grains | 10.4 | 16.8 | 26.5 | 0.7 to 1.4 | 0.8 s |

  The second turn took 12 % and 8 % longer than the first, as phones do when they get warm.
- The page in the browser: "Grains", the slowest place, holds 60 frames a second at 822 × 1676. That is 58 % of the pixels its screen has there.
- "Fallen rocks" in the page with GSR 2: 60 frames a second since rocks were made quicker, about 40 before.

On a Mac the land's samples and depths, which nothing reads once it is drawn, no longer take up memory: at 2560 × 1600 and high quality the app has 540 MB instead of 745, at the same speed. A phone may save as much or nothing: that has not been measured.

**Next, on that phone:** the benchmark, against the app from before this round. How long a new land takes, and whether the next land of "Endless flight" is there after two flights, without a late frame meanwhile. If it is not, a third flight goes over the same land. The places that matter for the benchmark are "Grains" and "Fallen rocks", the heaviest on a software driver, and "Slip face"; once with GSR 2 as what it compares. Battery and warmth over a day are not known either.

## Checked

All of this comes from software drivers (Mesa's llvmpipe, and SwiftShader in Chromium and in the emulator), so it says nothing about speed, warmth or battery.

| What | Result |
|---|---|
| Sand neither made nor lost while the dunes grow | 1.0000 of it kept in both sand seas. The finer squares have open edges and keep 0.9993 to 1.0011 |
| No sand steeper than it can lie (`cargo test`) | At most 0.5 % of any square lies steeper than 35.5° |
| Where sand is red (`cargo test`) | On all first lands hollows are redder than crests: 0.57 against 0.38 in the sand sea and 0.88 against 0.63 in the ridges, on a scale from 0 to 1. A finer square is as red on the whole as the wide land around it. How that compares with pictures from above: `PLAN.md`, section 2 |
| The first land is the same as before | Heights byte for byte; only the color has been added to the files |
| Bare ground | 21 and 43 % of the ridges lie bare with "Thin" and "Little", 18 % of the sand sea with "Thin". By eye from 600 m down to 6 cm |
| Which dunes a new land has (`cargo test`) | Of 5000 numbers each kind gets its share within 2 %. Looked at from above: one land of long ridges, one of giant crescents |
| Wind over a dune (`cargo test`) | For a dune of 2 m and 46 m in Morocco: 32 % more and less than the mean, the fastest 3.5 m before the crest. Measured: 27 % and 3.2 m. Nothing was tuned for that |
| Wind over the land (`cargo test`) | Against flat ground, in the sand sea: half of the crests get more than 1.35 times as much, a tenth 1.7 times, the slowest twentieth of the open ground less than 0.46. In the ridges 1.26, 1.44 and 0.58. A finer square goes on where the wider one ends, within 0.02 |
| Gusts (`check gusts`), in the shader itself, 128 hours | 17 % off the mean in an hour and 14 % in five minutes, measured in a storm 15 to 17 and 11 to 16 %. The strongest second has 1.54 times the mean (1.54 to 1.65), the weakest 0.47 (0.55 to 0.62), so lulls are a little too deep. Sand moves 31 and 11 % of the time where 26 and 6 % were measured. No jump when the clock of the wind goes round |
| Sand that slides (`check slides`) | In 12 seconds of full wind 1.4 m³ come to a stretch of 1100 m², no heap gets higher than half a meter and no hole deeper than 20 cm, and nothing runs faster than 1 m/s. The dust off the edge fills the sky on both sides of whoever stands behind it |
| Sand that runs over the ground (`check slides`) | At twelve moments the simulated piece holds 0.91 to 1.01 of the sand that the drawing counts on, and it keeps changing. Half of the streamers are wider than 0.34 m, and their middles 1 m apart |
| Sizes of the grains (`cargo test`) | By weight half is finer than 0.27 mm. They differ by 0.49 phi (Folk and Ward), fines under 0.125 mm are 2.4 % of the weight, and 1 grain in 100 is dark. In dunes: 0.16 to 0.30 mm, 0.35 to 0.7 phi, dark ones under 2 % |
| Never black | No black pixel at 10 places through a day with jumps of the clock (`check days`). Mean brightness never under 41 of 255 |
| Sand beside rock (`cargo test`) | Two walls and a boulder: a corner gets at least 1.3 times what lies before the straight wall, the tail behind the boulder gets lower with distance, before it lies nothing, and nothing is steeper than sand can lie |
| The page in Chromium | All ten places load and draw, four of them also with GSR 2, and the browser has nothing to say about them. One finger, two fingers, the thumb stick, the buttons for up and down, taps, mouse, wheel and keys do what they should, and the clock goes to midnight. If the graphics device is taken away, the page asks for another one and goes on. If something breaks, it says so and offers to start again |
| The same land as before (nine places, `native`) | Against a build from before the common controls, in the same moment: not one pixel is different |
| A new land | Lands from several numbers have been looked at from above and at their places. In Chromium one was made from start to end, in eight minutes on SwiftShader. On a graphics card it should take seconds, but nobody has measured that |
| How long a new land takes (`check zoom 5 3`) | Worked out for graphics cards 30, 100 and 300 times as fast as the software driver here, with 60 pictures a second, from the start until the place is there. The sand sea: 32, 14 and 9 s. The gravel plain: 10, 6 and 5 s, of which 4 are the way down. Without color in the sand it was 23, 10 and 6 s, and 7, 4 and 3 s; the color makes each step of wind a quarter longer. Which of these is most like a phone nobody has measured |
| Coming down to a new land (`check zoom 0 3`, `0 1` and `0 0`, `cargo test`) | One movement: it gets under way and comes to rest bit by bit, straight to the place, and only then it gets dark. From one picture to the next the speed changes by at most 0.12 % of the width of the view. Beside these pictures the processor is busy for at most 10 ms at once, and for 6 to 8 ms or less 95 times out of 100; with a land from nothing (`check zoom 5 3`) once for 46 ms, on the picture with which the view sets out. Before, one picture waited for 390 ms just as the view set out, another for 180 ms on the way, and it got dark in the middle. Not measured: how evenly the pictures come on a phone or a fast graphics card. The land is the same but for a slightly different red (0.1 to 0.5 of 255) |
| Ways of the flights (`cargo test`) | Four of each kind on the first lands: nobody comes closer to the ground than a third of the height meant for that spot, or nearer than 20 cm to a rock. No way turns by more than 14 degrees a second. Where rocks are the point, some are in view for at least 60 % of the time |
| Shots from an airplane (`cargo test`) | In the endless flight and at the places: the height stays the same within 5 cm, the way is straight, the ground is at least 9 m below in the flights and as far as meant at the places, and higher means faster: 4 to 50 m/s. A cut comes only in the dark. By eye every shot at the places and eight far flights in still pictures, and on the web page in Chromium "Moving", a finger that takes over, and the tour |
| Jumps while one flies | 60 pictures in a row, a thirtieth of a second apart, on four wide flights: none differs from its neighbors by more than the motion does, so no square of ground pops |
| Trembling close to the grains | Pictures a sixtieth of a second apart, 2 to 10 cm above the sand, on the way down and up, once with GSR 2: each moves on by as much as the last one, within 0.03 pixels (root mean square). Before it was 4 to 18, with pictures that stood still and then leapt by up to 47. Two tests keep the way itself that even, in flights and while the camera moves by itself at "Grains" |
| The endless flight (`check flights`) | Eight flights over four lands: over a crest, down to the grains; round a rock, high over crescents; along a crest, up from the grains; far, low over ripples. The sun is ahead in three of them, across in three and behind in two. The next land is made beside 1,500 to 1,700 pictures, a minute at 30 a second, so it is there before two flights are over; how much wind a phone's graphics card gets done in that time is not known. What the processor works out beside one of these pictures is mostly next to nothing, over 8 ms for 3 of 100, and at most 24 ms, on one core of a server that did much else. While a land is made the scene takes about 600 MB more memory than "The great dune", most of it for the graphics card |
| The endless flight over long ridges (`check flights 1 1`) | Two flights over land 1, over a crest and along one, both in the light. The next land was ready beside 1,777 pictures, and at most 12 ms of work came beside one of them |
| The endless flight over a new land (`check flights 5`) | Two flights over land 5, which is made from nothing, and the next one ready beside 2,000 pictures. (The check said at first that all was dark: it had looked before the new land had faded in) |
| The flights, by eye (`native`, `flight=` and `flights=`) | Each kind with the sun ahead, across and behind, and the first two flights at noon, at dusk and by moonlight. Not looked at on a real screen in motion |
| GSR 2 against a picture drawn in full, 824 × 1700 | At rest, after 15 frames, 1 to 2.4 of 255 off (root mean square), and 6 at "Grains", where hardly two pictures are alike. While the view moves 0.7 to 3.3, and while sand runs over the ground 1 to 2.2; then edges show small steps at twice the size. The first picture is right at once, and so is the first after a jump of the clock (`check odd`) |
| How sharp it draws (`cargo test`, `check sharp`) | It draws the share of its pixels that it is told, or that share of the window's if somebody chose it, with and without GSR 2. After going there and back the picture is the same as if nothing had happened. Whether there is time for more is up to the page and the app |
| The wallpaper calls (`check odd`) | 39 inputs, most of them odd, at 6 odd sizes, with and without GSR 2: no complaint from the driver |
| Choosing a place in the app (`check places`, and by eye through the library of the app, built for a computer) | Each choice is there in the next picture, on the first land, with little sand and with another land each day, with and without GSR 2, also right after a start, while the land is still being made. Once it is made, "Sun over the erg" changes over to it, "Slip face" stands in on the first land again until its own part is made, and going back is instant. A flight goes on to the next one meanwhile |
| Hands (`check hands`, `cargo test`) | A drag, a flick, two fingers, a walk and two taps move the view even if they come and go between two frames, and two taps on the sky bring it back. Behind the icons of a home screen nothing of that happens. Whoever goes to a spot never passes through a dune |
| The library for the wallpaper app, built for a computer | Draws through `wallpaper-app/tools/pictures.py`. A frame takes 0.9 ms of processor time, 1.5 at "Slip face" and 1.8 at "Grains", and about 3 in the first 20 frames at a place |
| The wallpaper in an Android 14 emulator, as an app with this scene alone (a copy of `wallpaper-app/android/build.py` with one folder and a name of its own, `app.scenes.dunes`) | After the last round, on a screen of 360 × 840: the scene's page opens and draws "Crescent ridges", then "Ripple field", and "Slow moves" moves the camera. At 1080 × 2520 no picture came within 15 minutes, and then Android itself crashed, not the app. With the common controls, one round earlier: the scene's page opens, another place, the thumb stick walks ahead, the buttons for up and down and the choices for resolution, frames a second and GSR 2 are there. Before them: works without a crash: the picker, the scene's page, one finger that turns the view, two that pull it along and spread, two taps that bring it back, GSR 2 switched on while it plays, the whole benchmark with "Upscaling", Android's preview and the home screen. After the last four rounds only the scene's page was tried again, this time with "Endless flight" alone: it draws. Two taps that lead on to the next flight were tried through the app's own calls (`pictures.py`), not with fingers. Before that also Android's gear, the lock screen, sleeping and waking, tilting, turning the screen, and leaving twice while it loads; behind another app and with the screen off it took no processor time |
| Flicker, by turning the view by a quarter of a pixel at a time | At "The great dune", "Crescent ridges", "Along the crest", "Ripple field" and "Slip face" at most 0.02 % of the pixels blink. At "Grains" 0.3 %, and at "Fallen rocks" 0.1 %, along the edges of small chips. That is without wind. With sand running over the ground, and time standing still, at most 0.003 % at the first three of them |
| The ground while one moves over it | No visible jump when a square is exchanged for a finer one, on three paths compared step by step |
| New shadows when the sun moves, in Chromium, two rounds ago | 7 to 17 ms of processor time a frame while the day passes, 15 to 30 while the hour is dragged |

How long a frame takes on a software driver (llvmpipe), the least of several, old and new in turns:

| | 540 × 1200, before | now | With GSR 2 at 720 × 1600, before | now |
|---|---|---|---|---|
| The great dune | 347 ms | 238 ms | | |
| Sun over the erg | | | 204 ms | 135 ms |
| Crescent ridges | 397 ms | 298 ms | | |
| Along the crest | | | 235 ms | 173 ms |
| Ripple field | 497 ms | 288 ms | | |
| Grains | 913 ms | 739 ms | 392 ms | 298 ms |
| Fallen rocks | 852 ms | 668 ms | 322 ms | 283 ms |

A phone may gain more or less than that: nobody has measured it there yet. The color and the sorted ripples cost nothing: a frame at 540 × 1200 takes 2 to 7 % less than the round before, because two looks at the noise per pixel have gone. The wind of the last round costs about nothing at "Smoking crests" and 2 to 3 % at "Fallen rocks" (the least of twelve each, on a computer whose times vary by 20 %). To work out how fast it is over a square of ground takes the processor 4 to 6 ms, once for each square, in pieces.

## Known flaws

- How fast sand loses its color is a guess, and far quicker than in nature. So the pattern is physics, but not the time it takes.
- Sand that has blown into the cracks of a rock has the mean color of all sand, not that of the sand beside it.
- Bare ground is one kind, damp mud with salt. Gravel plains, shrubs and rows of small dunes on thin sheets are missing.
- Grains that lie on the ground never move by themselves. Only what flies does, and what slides.
- The wind has one direction everywhere. Giant dunes turn a weak wind at night, and gusts sway; neither is in it. Dust devils and dust fronts are missing too.
- How many meters a second the setting "Wind" stands for is a guess: about 7 at half and 14 at full, ten meters above the ground.
- Every start of the app or the wallpaper makes the land anew if "Sand" is not "Deep" or "Land" is not the first one. Until that is done one sees the first land, and then it changes over. How long it takes on a phone is not known: on a software renderer the change came after 1,260 pictures (five and a half minutes, with much else going on), and with another place chosen every 60 pictures all three parts of the land were there after 2,820. Nothing keeps a land that was made.
- Lulls last for minutes, as they should. With the wind at half, wide places can look calm for so long.
- The wind does not follow the hour: the sources do not agree on when it is strongest.
- Slides at "Slip face" follow the setting, not the gusts that pass there.
- Sand slides at "Slip face" only. Other slip faces show traces of old slides, which are drawn and stay as they are.
- The land goes round after 2 or 8 km, and its rocks stand in the same spots again, though broken in another way.
- All flights go over the same two wide lands, the sand sea and the crescents with rocks, only at other spots of them. There are about 40 and 17 of those.
- In the flight one can turn the head and set the pace, but not leave the way.
- When the hour is dragged during a flight the sun goes on from where it is, so it may leave the side it was given. The next flight has it right again.
- A rock changes its form at 300, 800 and 1700 m from the eye. Whoever flies toward it can see that.
- How thick and how fast slides are is set by eye. The papers on them that would have numbers could not be read.
- With GSR 2 edges show small steps while the view moves fast, and while sand blows if there are only a few frames a second.
- The sky has not been compared in numbers with `study/sky.py`, only by eye with the photos.
- In the emulator the screen is black between the loading color and the first picture. There the first picture takes minutes, and it seems to be shown before it is drawn. A phone should wait for it: worth watching. (Right after the emulator has started all of its screen stays black for some minutes, the home screen too. That is not the app.)

## Not done

- **Furrows.** A finger drew them once, and they did not look like furrows in sand, so they are switched off. `marks.rs` and the shader still have them: `touch=` in `native` shows one.
- **The view from the top of the rocks** (photo 10), with its clouds. One can fly up there, but no place starts there.

## Learned

- **Smooth can be slow, and a check for one does not see the other.** When the view had learned to come down evenly, a new land took 11 s longer, on any graphics card. How much that may do at once was learned from steps of wind, but only from work worth half a step or more, and a step on the first, small grid is worth a quarter: so it never learned anything, and did one step with each picture. Much of the rest went in pieces that were said to take 0.2 ms and took 0.02. Only lands that were there already had been tried. The check now counts how long it takes, too, for a land from nothing.
- **What nobody sees on a still picture shows once it moves.** While a land was made the pictures came late now and then, and as long as the view stood still that was fine. But the search for the places ended just when the view set out, so the longest wait of all fell on its first picture. Now all of that goes in small pieces, the graphics card gets 8 ms of work at once instead of 40 while the view moves, and long work is counted by what it costs: looking for still air over the wide land took as long as ten steps of wind, and nobody had counted it.
- **What waits in silence looks broken.** Whoever chose a place while the app still made its land got nothing at all, for as long as that took, and each further choice threw away what was half made. The first land is always there, so it stands in now. No check had chosen a place on a land that was not ready.
- **What looks like weather is often one number for all of it.** All crests smoked at once because all had the same wind. The land knew better: the rule that grew the dunes also says how fast the air is over each of them.
- **Fit what was measured, then check something else that was.** The strengths of the gusts were chosen by how much the wind varies. How often sand moves was not looked at, and came out nearly right by itself.
- **Two layers that show the same thing have to hand it over.** The dust on the ground ended where the dust in the air began, and that was a seam. Now one fades while the other comes.
- **Color is a memory of where the wind has been.** Red patches laid over the land by noise looked like patches laid over the land. Once the sand carried its color with it, the red came to lie where the pictures have it, and nobody had to say where.
- **A picture of noise has corners.** Drawn a meter wide and looked at from a hand's breadth away, cracks bent by it turned into stairs. Sines have none.
- **An airplane does not know the ground.** A camera that stays 30 m above every dune goes up and down like a boat, and nothing comes nearer or falls away. At one height the same dunes have a size. The speed has to go with the height, too, but not in proportion: at 1.5 · h^0.6 m/s both a drone and an airplane look right.
- **A finer square ends somewhere, and whoever flies sees where.** Slopes, and how much sky a spot sees, were worked out as if each square went round like the whole land does, so its edges saw the opposite edge as a wall. From the ground that was a dark line somewhere; from above it was a frame.
- **How exact a number has to be depends on who looks.** Half a millimeter is nothing to somebody who stands, and forty pixels to somebody who lies on the sand. What is large and what is small must not go into one number of 32 bits: here the way is worked out in 64 bits, and the shader takes the height of the eye off each point of the land before it adds anything up.
- **A single picture never trembles.** The flights had been looked at one picture at a time, some seconds apart. Motion has to be measured from one frame to the next.
- **Ask how often a number changes before asking how to find it faster.** Most of what the ground needed for each pixel is nearly the same for its neighbors. Moving that to the corners of the cells, or into one table for the whole picture, brought more than any trick in the shader.
- **Placed by chance, rocks look like props.** One map of how high the bedrock lies settles three things at once: where rocks stand, that they stand in company and in line, and how deep the sand is beside them.
- **An endless way is not an endless flight.** The land went on without a seam and without an end, and after two minutes one had seen it all. What keeps one watching is a change of height, of light and of what is near. A moment of dark between two flights costs nothing, and it made 800 lines that exchanged land in secret unnecessary.
- **A rule that picks views has to know what is in view.** The one that looks for good light counted sunny slopes behind a crest as well, and so it picked a flight that began before a wall of shade.
- **Try out many and take the best.** Nobody can say beforehand which way through dunes is beautiful, but what spoils one is easy to say: a slope before the eye, rocks behind a dune, a jolt, flat light. 160 tries take a tenth of a second.
- **A number that nobody reads looks like one that works.** For three rounds the light that should have gone down between two places was handed to the shaders, and none of them used it. Pictures alone did not tell; now `check odd` does.

- **Rock looks like a wall of bricks when each layer has its own joints.** Real joints run through several layers, stop at older ones, and stay shut until something falls out. That, more than any roughness, made it look like rock.
- **Noise makes stones, facets make rock.** Smooth noise, however fine, looks like weathered pebbles or bark. Pieces that came off one after the other, each leaving a flat face and a step, look broken.
- **Detail that is thinner than a pixel has to fade before it gets there.** Cracks blinked until they faded at a third of the size at which they first seemed too small, counted along the face and not toward the eye.
- **Sort triangles by size before cutting them up.** Whole groups were cut as finely as their longest triangle needed. Splitting each group into three by length halved the work without a change one can see.
- **Work that takes a third of a second can be done in slices without threads.** Breaking a rock is one long function. Written as `async`, it stops every 0.2 ms, and each frame goes on with it a little: at most 7 ms at once instead of 220 (18 instead of 370 for the largest). At the start all processors share the rocks; a page has only one, and needs about a second for them.
- **Count what the graphics card gets, not what one sees.** At "Fallen rocks" it cut up a million triangles a frame, and most were beside the picture, looked away, or were cut for a neighbor that is nearer. Now the processor looks at each triangle, and only when the eye has moved by a fiftieth of the way to the nearest rock or turned by 1.4°: 0.22 million are left, in 13 steps instead of 254. So that no gap opens, each side of a triangle is cut for itself, and two neighbors come to the same number.
- **Whoever makes the ground higher has to tell all who ask how high it is.** The new piles were cut off at the lower edge of the picture: the squares of ground there had been left out, as the bare land would not have reached into view.
- **Look sizes up before trusting the eye.** The first grains looked right and were liked, yet all of one size, sorted better than nearly any dune. Real sand looks livelier.
- **Noise that is pushed along never looks like dust in the wind.** All of it goes at one pace, and it lies in even bands. Air that turns and swallows itself does not have to be large or exact for that: a row of 96 eddies in a slice, and eight slices for all crests, are enough.
- **What bends dust has to change with height too.** The noise that tears the slices apart changed along the wind and across it, but hardly upward. Whoever looked with the wind saw the dust hang in upright streaks, like a curtain. Fine detail made it worse, because far behind an edge the noise is stretched fourteen times.
- **A pixel on an edge shows two things.** The dust is drawn at half the size, and pixels that show part of a crest and part of what lies behind it took a mean of both sides: teeth, and rows of dots. Now each part gets its own dust, looked up at the neighbor that shows only that part.
- **Measure what a simulation makes.** From above the streamers looked right, close by they were broad straight strips. They were nearly three times as wide as real ones, which ten lines of Python tell. And from afar, threads that are still sharp look like scratches: there only long, soft ones are drawn.
- **A pattern in small squares that shows after some seconds is the method, not the sand.** Sliding sand got a hatching along the grid until the slope was taken over three squares by three. And numbers of 16 bits lose a change that is small for each step: the slow smoothing of old slides now comes in one step of 120.
- **The edge of a long shadow has two halves.** The sweep over the land forgot the far crest where the middle of the sun comes out, so the lighter half was missing, and the shadow ended in steps as wide as the grid. It follows the lowest edge of the sun now, where the first light is lost.
- **A test for the near or far side of a body only shows its fault from inside.** The dust behind a crest was drawn by the wrong side of the wedge it is in: from outside nobody could tell, but whoever stood in one saw the dust end in the middle of the sky.
- **A photo of the moon is not what one sees.** Exposed for the night, the dust round it becomes a large bright disc, and that looks like a sun.
- **Fingers are quicker than frames.** Whoever looks only at which ones are down now misses a drag that began and ended since. A slow emulator showed it at once.
- **What takes many pictures to get right must also be right in the first.** GSR 2 keeps what it knew where its weights cancel out, and in the first picture that is nothing: stripes for a second or two.
- Dunes of one size come from one wind and one start. Old giants and young dunes on top of them take two generations, each with cells and steps of its own size.
- Sand that slides along eight ways gives slip faces with flat facets and a zigzag at their foot. To lay each face anew under a smooth edge is easier than to teach the simulation more ways.
- **Glints blink for three reasons**, and each needs its own cure. Where a picture of grains is made smooth between two of them, their faces are mixed, and some mixture always throws the sun at us: a row of dots along every edge. Seen flat, a face is thinner than a pixel, and is hit or missed. And a very bright dot gets a hard edge, however softly it fades: limit how bright it is first, then let it fade.
- Grains that a photo would show out of focus need no faces, only their glints. That looks better, and is faster.
- Glare has to be made from the picture that is already out of focus. Made from the sharp one, every soft disc has a bright dot in its middle.
- **What looks like a flaw of the ground can be the sand in the air.** Far crests had teeth against the sky. They were ribbons of blown sand, each level, and on a crest that climbs they stood like stairs. Without wind the teeth were gone, which was quicker to see than any reason thought up before. Now each ribbon lies along its crest, and noise finer than a pixel is left out of it.
- **Two things made the picture black for good.** A panic in Rust: the page stays, but nothing draws any more. It came when the clock jumped while the shadows of the hour before were half done. And single pixels far below zero: with several samples a pixel, a thin streak is also worked out for points outside it, and the glare spreads one bad pixel over half the picture. So what goes into the glare has to be clamped, and the page has to say when it stops.
- **A finer square of land needs its wind from the land around it.** With its edges cut off, the wind took them for cliffs and left a frame of low ridges in the sand. Nobody saw it before one could fly.
- **Hard ground must lie far below.** The wind digs every hollow down to it, and then the floor shows.
- **Slides need far more time than one thinks.** With a few rounds after each step the great dunes ended with slopes of 45°. Going from the highest point to the lowest moves sand to the foot in one go, and long slopes are first settled on a grid four times as wide.
- The time step of the simulation has to grow with the square of the cell, or dunes hardly grow.
- Even sand and regular seasons give even ridges. Patchy sand, wandering winds and rocks make them look real.
- A crest that runs askew over a 4 m grid shows as a row of steps against the sky. It is smoothed a little while loading.
- Shadows are found by the processor, row by row as the light goes. Keeping them in those rows, without turning them back, and packing them into 16 bits without a branch made that two to seven times faster, and the pictures stayed the same to the last bit.
- What stands behind the skyline need not be drawn. While the viewer rests, a few squares in every frame are checked for that and then left out.
