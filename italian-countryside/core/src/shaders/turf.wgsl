// The colour of the sward from above, kept for the plants, which take it on farther off.
@fragment fn fs(i: Full) -> @location(0) vec4f {
  let p = (i.uv - 0.5) * LAND_N * NEAR_STEP;
  return vec4f(sqrt(sat3(turf_at(p, 1.2).turf)), textureSampleLevel(t_lie, s_clamp, near_uv(p), 0.0).w);
}
