struct Drop { pos: vec3f, life: f32, vel: vec3f, size: f32 };
@group(2) @binding(0) var<storage, read> drops: array<Drop>;
@group(2) @binding(1) var t_depth: texture_depth_2d;
struct SOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) k: vec4f, @location(2) wpos: vec3f };
@vertex fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) i: u32) -> SOut {
  let d = drops[i];
  var o: SOut;
  if (d.life <= 0.0) { o.clip = vec4f(2.0, 2.0, 0.0, 1.0); return o; }
  let mist = (i & 3u) == 0u;
  let c = vec2f(f32(vi & 1u), f32(vi >> 1u)) * 2.0 - 1.0;
  let to = normalize(F.cam.xyz - d.pos); let dist = distance(F.cam.xyz, d.pos);
  // mist right in front of the eye would only cost layer upon layer of drawing
  let clear = select(smoothstep(0.3, 1.2, dist), smoothstep(1.8, 6.0, dist), mist);
  if (clear <= 0.0) { o.clip = vec4f(2.0, 2.0, 0.0, 1.0); return o; }
  var a = F.right.xyz; var b = F.up.xyz; var len = 1.0;
  if (!mist) { // drops smear along their path
    let v = d.vel - to * dot(d.vel, to); let s = length(v);
    if (s > 0.05) { b = v / s; a = normalize(cross(b, to)); len = 1.0 + min(s * 0.018 / d.size, 5.0); }
  }
  // keep far drops at least a pixel wide, and fainter for it
  let least = dist * F.up.w * 2.0 * F.res.w * 0.8;
  let size = max(d.size, least);
  let thin = sq(d.size / size);
  let p = d.pos + (a * c.x + b * (c.y * len)) * size;
  o.clip = F.vp * vec4f(p, 1.0); o.uv = c; o.wpos = p;
  let fade = select(smoothstep(0.0, 0.3, d.life) * 0.9 * max(thin, 0.12), smoothstep(0.0, 0.5, d.life) * smoothstep(1.0, 0.85, d.life) * 0.16, mist);
  o.k = vec4f(fade * clear, select(0.0, 1.0, mist), d.size, dist);
  return o;
}
@fragment fn fs(i: SOut) -> @location(0) vec4f {
  let r = dot(i.uv, i.uv);
  if (r > 1.0) { discard; }
  let mist = i.k.y > 0.5;
  var a = i.k.x * select(smoothstep(1.0, 0.45, r), sq(1.0 - r), mist);
  if (mist) {
    let n = textureSampleLevel(t_noise, s_rep, i.wpos.xy * 0.9 + i.wpos.z * 0.7, 0.0).r;
    a *= smoothstep(0.30, 0.70, n) * 1.5;
    let gap = (lin_z(textureLoad(t_depth, vec2i(i.clip.xy), 0)) - lin_z(i.clip.z));
    a *= sat(gap / 0.35);
  }
  let v = normalize(i.wpos - F.cam.xyz);
  let c = dot(v, F.key.xyz);
  let fwd = 0.55 + 1.3 * pow(sat(c), 6.0);
  let sun = F.key_col.rgb * shadow_hard(i.wpos);
  let l = sun * fwd * 0.30 + ambient(vec3f(0.0, 1.0, 0.0)) * 0.9;
  let blue = vec3f(0.03, 0.34, 0.58) * F.misc.w * 0.012;
  return vec4f((l * vec3f(0.92, 0.96, 1.0) + blue) * a, a);
}
