// Notes which fireflies reach into each cell round the visitor (`lamps.wgsl`)
@group(1) @binding(0) var<storage, read_write> lamps: array<array<vec4f, LAMPS_MOST>>;
var<workgroup> flies: array<vec4f, FLIES>;

@compute @workgroup_size(64)
fn cs(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) i: u32) {
  for (var k = i; k < FLIES; k += 64u) {
    let m = mote_at(k);
    // at the edge of the swarm they come and go: there they give no light
    flies[k] = vec4f(m.at, m.bright*m.night*m.there*sstep(22.0, 16.0, distance(m.at.xz, F.cam.xz)));
  }
  workgroupBarrier();
  let cell = group.x*64u + i;
  let across = u32(LAMPS_ACROSS);
  let corner = F.cam.xz + (vec2f(vec2u(cell % across, cell/across)) - f32(LAMPS_ACROSS)*0.5)*LAMP_CELL;
  var n = 0;
  for (var k = 0u; k < FLIES && n < LAMPS_MOST; k++) {
    let l = flies[k];
    let gap = l.xz - clamp(l.xz, corner, corner + LAMP_CELL);
    if l.w > 0.01 && dot(gap, gap) < LAMP_REACH*LAMP_REACH {
      lamps[cell][n] = l;
      n++;
    }
  }
  if n < LAMPS_MOST {
    lamps[cell][n] = vec4f(0.0);
  }
}
