// Turns the numbers of what grows into draws
struct Draw {
  corners: u32,
  instances: u32,
  corner: u32,
  base: u32,
  first: u32,
}
const FIELDS = 11u;
@group(0) @binding(0) var<uniform> fields: array<Field, FIELDS>;
@group(0) @binding(1) var<storage, read> counts: array<u32, FIELDS>;
@group(0) @binding(2) var<storage, read_write> grown: array<Grown>;
@group(0) @binding(3) var<storage, read_write> draws: array<Draw, FIELDS>;

@compute @workgroup_size(FIELDS)
fn cs(@builtin(local_invocation_index) i: u32) {
  let first = fields[i].first;
  let lot = fields[i].lot;
  var n = min(counts[i], fields[i].most);
  // what is left of the last instance stays blank: all its corners fall together
  while n % lot > 0u {
    grown[first + n] = Grown();
    n++;
  }
  draws[i] = Draw(fields[i].corners, n/lot, fields[i].corner, 0u, 0u);
}
