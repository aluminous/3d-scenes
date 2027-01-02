# How high dunes are, at every size

A short review, January 2027: how the heights and distances of dunes vary in real deserts, how the sand sea of this scene compares, and what was changed for it.

**In short:** the great dunes of the scene are as high, as far apart and as uneven as real star dunes. What was missing are the small dunes that ride on them. Between 16 and 64 m from one to the next, the scene was three to six times too smooth. Small dunes lie on the large ones now, which themselves stay where they were.

![Heights of dunes by size, in the scene and in deserts](heights.png)

## What others found

- **Dunes come in sizes, on top of each other.** Giant dunes stand 300 m to 3.5 km apart, and smaller ones, some tens of meters long, ride on them (Andreotti and others 2009).
- **The small ones begin at some 20 m.** That is the shortest wave that wind can build up from flat sand. On a dune 40 m high in Morocco the waves are 20 to 28 m long. They run up the slope and grow into each other (Elbelrhiti, Claudin and Andreotti 2005).
- **Giants in the Rub' al Khali** are 144 m high and 3.05 km apart on the whole. Heights differ by 22 % and distances by 40 % (standard deviation against the mean; Al-Masrahy and Mountney 2013).
- **Simple long dunes in the Namib** are 22 m high, from 7 to 66 m, and 972 m apart, from 475 m to 2.7 km ([thesis](https://core.ac.uk/download/189218765.pdf)).
- **Stars:** Lala Lallia in Morocco is 100 m high and 700 m wide ([Bristow and Duller 2024](https://pmc.ncbi.nlm.nih.gov/articles/PMC10909956/)). The highest dunes of all, in the Badain Jaran, reach about 450 m ([2021](https://www.mdpi.com/2072-4292/13/23/4915)).
- **What ends their growth is open.** It may be the height of the lower air (Andreotti and others 2009), or only time and sand (Gunn and others 2022).

## How it was measured

Numbers in papers are for one kind of dune at a time. To compare all sizes in the same way, the heights of each land were split into bands, each twice as wide as the one before. A height here is that of an even wave which varies as much as the land does in that band.

- **Large dunes:** radar heights with a point every 30 m (Copernicus GLO-30), for nine dune fields: star dunes near Sossusvlei, long ones in the Namib, the Badain Jaran, three pieces of the Rub' al Khali, Issaouane, the Grand Erg Oriental and the Gran Desierto.
- **Small dunes:** laser scans with a point every meter (USGS 3DEP), seven squares of 2 km in the Algodones Dunes and the Great Sand Dunes.

## Large dunes: they match

Mean height in meters, by the distance from one to the next:

| | 64 to 128 m | 128 to 256 | 256 to 512 | 512 to 1024 | 1 to 2 km | 2 to 4 km |
|---|---|---|---|---|---|---|
| **The scene** | 2.7 | 6.3 | 15.7 | 31.4 | 43.9 | 39.0 |
| Star dunes, Namib | 2.9 | 6.2 | 14.0 | 26.2 | 40.3 | 38.4 |
| Badain Jaran | 3.3 | 6.3 | 13.4 | 27.4 | 51.6 | 81.1 |
| Liwa, Rub' al Khali | 2.5 | 3.9 | 7.4 | 14.7 | 29.2 | 38.2 |
| Long dunes, Namib | 1.7 | 3.2 | 6.8 | 14.7 | 29.2 | 37.4 |
| Long dunes, Rub' al Khali | 1.3 | 1.9 | 3.7 | 8.4 | 18.8 | 21.6 |
| Issaouane | 1.9 | 2.9 | 4.7 | 7.8 | 15.2 | 25.0 |
| Lone stars, Rub' al Khali | 1.6 | 2.9 | 5.7 | 9.0 | 10.1 | 7.6 |
| Gran Desierto | 2.0 | 3.2 | 5.4 | 8.1 | 10.3 | 10.0 |
| Grand Erg Oriental | 1.9 | 2.6 | 3.9 | 4.9 | 5.8 | 7.5 |

So this is one of the wild sand seas, as a land with "The great dune" should be. How much heights differ from place to place fits as well. In a circle 1 km wide the land rises by 135 m in the middle case and by 191 m in the wildest tenth; near Sossusvlei that is 131 and 186 m. Nothing was changed here.

"Crescent ridges", the land with lower dunes, was already close to the Algodones Dunes at all sizes, and was left alone.

## Small dunes: they were missing

The height that half of the land exceeds, in meters, near the two places where the scene has finer ground:

| | 16 to 32 m | 32 to 64 | 64 to 128 | 128 to 256 | Peaks of 0.5 to 8 m on 1 km² |
|---|---|---|---|---|---|
| Algodones Dunes, three squares | 0.63 to 0.93 | 1.5 to 2.0 | 2.1 to 3.3 | 2.5 to 5.2 | 75 to 256 |
| Great Sand Dunes, four squares | 0.56 to 0.73 | 1.7 to 1.9 | 4.0 to 4.5 | 7.2 to 9.0 | 18 to 49 |
| The scene before | 0.10 to 0.14 | 0.44 to 0.64 | 1.7 to 2.2 | 6.3 to 7.1 | 1 |
| **The scene now** | 0.34 to 0.43 | 0.97 to 1.21 | 2.4 to 3.1 | 6.6 to 7.7 | 11 to 14 |

The simulation could not make them. Its wind needs 5 m to take up all the sand it can carry, and the land it blows over has a point every 8 m. Real wind needs about 1 to 2 m, and with that the small dunes take far more steps to grow than there is time for while somebody waits for a new land.

## What was changed

- `core/src/riders.rs` lays small dunes over the sand, about 100 m apart on all of the land and 42 m apart on the finer squares, as high as the scans show them and very uneven in size. Then the wind goes over them, which gives them their slip faces.
- They take their sand from between them, so the land gets neither higher nor lower. On slip faces, in still air and where sand lies thin there are none.
- New lands get them as well.
- The first land has them too. Four viewpoints moved by 4 to 46 m, because small dunes had changed what one sees from there.

![The scene before and now](heights-before-after.jpg)

*From the top: above "Sun over the erg" in the evening and in the morning, from the same two points. "The great dune" and "Smoking crests", from where the scene shows them then and now.*

## What still differs

- Between 16 and 64 m they are half to two thirds as high as real ones.
- Farther than 1 km from a viewpoint there are only those about 100 m apart, as the land has a point every 8 m there.
- Both laser scans are from America, as no free ones of the great deserts were found.

## Sources

- Andreotti, Fourrière, Ould-Kaddour, Murray and Claudin 2009, [Giant aeolian dune size determined by the average depth of the atmospheric boundary layer](https://www.nature.com/articles/nature07787)
- Elbelrhiti, Claudin and Andreotti 2005, Field evidence for surface-wave-induced instability of sand dunes, Nature 437; and on how soon wind is full of sand, [this paper](https://arxiv.org/pdf/0806.3931)
- Al-Masrahy and Mountney 2013, [Dunes and the ground between them in the Rub' al Khali](https://eprints.whiterose.ac.uk/80266/)
- Gunn and others 2022, [What sets aeolian dune height?](https://link.springer.com/article/10.1038/s41467-022-30031-1)
- Heights: Copernicus DEM GLO-30, © DLR e.V. 2010–2014 and © Airbus Defence and Space GmbH 2014–2018, provided under COPERNICUS by the European Union and ESA; and USGS 3DEP, surveys CA_SaltonSea_EarthMRI_2021 and CO_SanLuisJuanMiguel_2020
