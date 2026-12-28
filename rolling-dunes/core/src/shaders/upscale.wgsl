// Makes a large picture of small ones: Snapdragon Game Super Resolution 2, in its version with two passes in fragment
// shaders (sgsr/v2/include/glsl_2_pass_fs of https://github.com/SnapdragonStudios/snapdragon-gsr). Each small picture is
// shifted by another part of a pixel, so that many of them together know what lies between the pixels of one.
//
// Changed for this scene: written in WGSL; near is large and far is 0; the colors are bent into the range that the method
// expects and back again; how far away things are is made large, too; and as the ground does not move, a view that hardly
// moves remembers for longer, and keeps single bright grains, which the original would take for a mistake, without dark rings
// round them.
//
// Copyright (c) 2023-2024, Qualcomm Innovation Center, Inc. All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are met:
//
// 1. Redistributions of source code must retain the above copyright notice,
//    this list of conditions and the following disclaimer.
//
// 2. Redistributions in binary form must reproduce the above copyright notice,
//    this list of conditions and the following disclaimer in the documentation
//    and/or other materials provided with the distribution.
//
// 3. Neither the name of the copyright holder nor the names of its contributors
//    may be used to endorse or promote products derived from this software
//    without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
// AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
// IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
// ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
// LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
// CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
// SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
// INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
// CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
// ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
// POSSIBILITY OF SUCH DAMAGE.
//
// SPDX-License-Identifier: BSD-3-Clause

struct Up {
  // what the picture before was taken with: a direction times these is where it lies there, times how far ahead that is
  right: vec4f, up: vec4f, ahead: vec4f,
  moved: vec4f, // how far the eye has come since; 1 if there is no picture before
  size: vec4f,  // of a small picture; by how much of its pixels this one is shifted
  scale: vec4f, // how many times larger the large one is, and how wide the box may be for that; the widest angle; 1 if the view moves
  rest: vec4f,  // how much is known about what does not move, against what is usual; a number of this picture, 0 to 1
}
@group(1) @binding(0) var<uniform> u: Up;
@group(1) @binding(1) var small_t: texture_2d<f32>;
@group(1) @binding(2) var way_t: texture_2d<f32>;
@group(1) @binding(3) var last_t: texture_2d<f32>;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), vec2f(p.x*0.5 + 0.5, 0.5 - p.y*0.5));
}

// First pass, small: how far each point has come since the picture before, in parts of the picture; how much of it lies
// along an edge that may have hidden it; and whether it changes by itself
@fragment fn fs_way(v: Out) -> @location(0) vec4f {
  let one = 1./u.size.xy;
  let own = textureSampleLevel(small_t, smooth_, v.uv, 0.).a;
  let changes = select(0., 1., own < 0.);
  if u.scale.w == 0. { return vec4f(0., 0., 0., changes); }
  // 1 / how far away: of 4 x 4 points, this one the second of the second row
  let corner = v.uv - 0.5*one;
  let a = abs(textureGather(3, small_t, smooth_, corner));
  let b = abs(textureGather(3, small_t, smooth_, corner + vec2f(2.*one.x, 0.)));
  let c = abs(textureGather(3, small_t, smooth_, corner + vec2f(0., 2.*one.y)));
  let d = abs(textureGather(3, small_t, smooth_, corner + 2.*one));
  let middle = max(max(a.y, b.x), max(c.z, d.w));
  let a4 = max(max(a.x, a.y), max(a.z, a.w));
  // the nearest of the nine points round this one: along an edge everything goes with the thing in front
  let near_ = max(max(a4, max(b.x, b.w)), max(max(c.z, c.w), d.w));
  var hidden = 0.;
  if middle > 1e-6 {
    let b4 = max(max(b.x, b.y), max(b.z, b.w));
    let c4 = max(max(c.x, c.y), max(c.z, c.w));
    let d4 = max(max(d.x, d.y), max(d.z, d.w));
    let apart = 1.37e-5*u.scale.z*length(u.size.xy)*middle;
    let same = min(vec4f(apart)/(abs(vec4f(middle) - vec4f(a4, b4, c4, d4)) + 1.19e-7*middle), vec4f(1.));
    hidden = sat(1. - 0.25*dot(same, vec4f(1.)));
  }
  let at = vec2f(v.uv.x*2. - 1., 1. - v.uv.y*2.) - f.face.zw;
  let to = normalize(f.ahead.xyz + f.right.xyz*at.x + f.up.xyz*at.y) + u.moved.xyz*near_;
  let was = vec2f(dot(to, u.right.xyz), dot(to, u.up.xyz))/max(dot(to, u.ahead.xyz), 1e-6);
  return vec4f((at - was)*vec2f(0.5, -0.5), hidden, changes);
}

fn lanczos(far2: f32) -> f32 {
  let y = far2 - 1.;
  let w = (0.75*y + y*y)*y*y;
  // half of what is less than 0, or every glint gets a dark ring
  return max(w, w*0.5);
}
// What the method was made for are the colors of a picture, from 0 to 1. Ours have no upper end
fn bent(c: vec4f) -> vec4f {
  let k = max(c.rgb, vec3f(0.))*(f.look.x/l.sun.w);
  return vec4f(k/(1. + max(k.r, max(k.g, k.b))), abs(c.a));
}
fn straight(c: vec4f) -> vec4f {
  return vec4f(c.rgb/max(1. - max(c.r, max(c.g, c.b)), 2e-4)*(l.sun.w/f.look.x), max(c.a, 0.));
}
// To the numbers that the picture can hold: by chance to the one above or below, so that on average nothing is lost. Always
// down, or to the nearest, and thousands of little steps toward a color would never get there
fn held(c: vec4f, at: vec2f) -> vec4f {
  let step = bitcast<vec4f>(bitcast<vec4u>(max(c, vec4f(1e-4))) & vec4u(0x7f800000u))/1024.;
  let by = fract(52.9829189*fract(dot(floor(at), vec2f(0.06711056, 0.00583715))) + u.rest.y + vec4f(0., 0.25, 0.5, 0.75));
  return floor(c/step + by)*step;
}
struct Sum { color: vec4f, much: f32, middle: vec4f, spread: vec4f, all_: f32, least: vec4f, most: vec4f }
fn take(s: ptr<function, Sum>, c: vec4f, off: vec2f, sharp: f32, narrow: f32) {
  let far2 = dot(off, off);
  let w = lanczos(sat(far2*sharp));
  (*s).color += c*w;
  (*s).much += w;
  let near_ = exp(far2*narrow);
  (*s).middle += c*near_;
  (*s).spread += c*c*near_;
  (*s).all_ += near_;
  (*s).least = min((*s).least, c);
  (*s).most = max((*s).most, c);
}

// Second pass, large: what is known already, and what the new picture adds to it
@fragment fn fs_join(v: Out) -> @location(0) vec4f {
  let end = vec2i(u.size.xy) - 1;
  let at = clamp(v.uv + u.size.zw/u.size.xy, vec2f(0.), vec2f(1.));
  let i = min(vec2i(at*u.size.xy), end);
  let way = textureSampleLevel(way_t, smooth_, at, 0.);
  let hidden = way.z;
  let fast = length(way.xy*f.size.xy)*2.;
  let before = bent(textureSampleLevel(last_t, smooth_, clamp(v.uv - way.xy, vec2f(0.), vec2f(1.)), 0.));

  // the five nearest points of the small picture
  let sharp_ = 0.5*mix(u.scale.x, max(1., 0.3 + 0.3*u.scale.x), 0.25*hidden);
  let sharp = sharp_*sharp_;
  let narrow = mix(-2., -3., sat(fast*0.02));
  let off = vec2f(i) + 0.5 - u.size.zw - v.uv*u.size.xy;
  let first = bent(textureLoad(small_t, i, 0));
  var s = Sum(vec4f(0.), 0., vec4f(0.), vec4f(0.), 0., first, first);
  take(&s, first, off, sharp, narrow);
  take(&s, bent(textureLoad(small_t, min(i + vec2i(1, 0), end), 0)), off + vec2f(1., 0.), sharp, narrow);
  take(&s, bent(textureLoad(small_t, max(i - vec2i(1, 0), vec2i(0)), 0)), off - vec2f(1., 0.), sharp, narrow);
  take(&s, bent(textureLoad(small_t, min(i + vec2i(0, 1), end), 0)), off + vec2f(0., 1.), sharp, narrow);
  take(&s, bent(textureLoad(small_t, max(i - vec2i(0, 1), vec2i(0)), 0)), off - vec2f(0., 1.), sharp, narrow);
  let middle = s.middle/s.all_;
  let spread = sqrt(abs(s.spread/s.all_ - middle*middle));
  let slack = vec4f(vec3f(0.075), 0.);
  // where the weights cancel out, the sum says nothing: there, and in a first picture, the middle has to do
  let much_ = max(s.much, 0.02);
  let fresh = select(clamp(s.color/much_, s.least - slack*0.1, s.most + slack), middle, s.much < 0.02 || u.moved.w > 0.5);
  let much = much_/3.;

  // how much what is known counts: less where it was hidden, or is on its way
  var known = 1. - hidden;
  known = min(known, mix(known, much*10., sat(10.*fast)));
  known = min(known, mix(known, much, sat(fast*0.05)));
  // it may not be too different from what is here now
  let loose = mix(u.scale.y, 1., max(hidden, sat(fast*0.05)));
  let least = max(s.least, middle - spread*loose);
  let most = min(s.most, middle + spread*loose);
  let inside = clamp(before, least, most);
  let still = 1. - sat(fast*0.5);
  let trust = select(1., mix(still, 0.3*step(fast, 1e-4), sat(way.w)), any(before.rgb < least.rgb) || any(before.rgb > most.rgb));
  let old = mix(inside, before, trust);
  known = mix(min(known, 0.1), known, trust);
  known *= mix(mix(1., u.rest.x, still), min(u.rest.x, 1.), sat(way.w));
  let share = clamp(much/max(known + much, 1.19e-7) + u.moved.w, 0., 1.);
  return held(straight(mix(old, fresh, share)), v.at.xy);
}

// In place of the second pass where Apple's MetalFX has put the pictures together, which is `last_t` then: that has lost how
// far away everything is
@fragment fn fs_finish(v: Out) -> @location(0) vec4f {
  let at = clamp(v.uv + u.size.zw/u.size.xy, vec2f(0.), vec2f(1.));
  return vec4f(max(textureLoad(last_t, vec2i(v.at.xy), 0).rgb, vec3f(0.)), abs(textureSampleLevel(small_t, smooth_, at, 0.).a));
}
