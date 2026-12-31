// Chance, and whether there is light behind the window with this number: they light up one by one at dusk and go dark towards midnight
float hs(float n){ return fract(sin(n*12.9898)*43758.5453); }
float awake(float id){ return smoothstep(0.,.10,uNight-.18-.55*hs(id+11.))*smoothstep(-.03,.03,hs(id+4.)-uLate*.62); }
