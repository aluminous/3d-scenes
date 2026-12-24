// The mist in front of us is kept in slices that grow thicker with distance: which one is `d` metres ahead, from 0 to 1, and back
const VEIL_NEAR = 1.0;
const VEIL_FAR = 1800.0;

fn slice_at(d: f32) -> f32 {
  return log(max(d, VEIL_NEAR)/VEIL_NEAR)/log(VEIL_FAR/VEIL_NEAR);
}

fn slice_far(s: f32) -> f32 {
  return VEIL_NEAR*pow(VEIL_FAR/VEIL_NEAR, s);
}
