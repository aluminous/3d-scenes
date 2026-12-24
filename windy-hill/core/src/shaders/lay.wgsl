// Notes which rock is in front: its normal, folded onto a square (2 x 12 bits), half of how open the sky is (8), how far the stone was cut
// back (16) and which copy it is (16). `rock.wgsl` reads it
@fragment
fn fs(frag: V) -> @location(0) vec2u {
  let n = frag.N/(abs(frag.N.x) + abs(frag.N.y) + abs(frag.N.z));
  let e = select(n.xy, (1.0 - abs(n.yx))*select(vec2f(-1.0), vec2f(1.0), n.xy >= vec2f(0.0)), n.z < 0.0);
  let m = vec2u(round((e*0.5 + 0.5)*4095.0));
  let sky = u32(round(clamp(frag.own.y, 0.0, 1.0)*255.0));
  let back = u32(round((clamp(frag.own.x, -1.0, 1.0)*0.5 + 0.5)*65535.0));
  return vec2u(m.x | (m.y << 12u) | (sky << 24u), back | (frag.copy << 16u));
}
