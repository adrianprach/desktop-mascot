/// Unified WGSL shader suite matching `mac/Sources/Body.swift` shader modifiers.
///
/// Order in vertex shader matches SceneKit exactly:
/// 1. 4-bone LBS skinning (for skinned parts, transforming into `root` local space).
/// 2. Capture `spot = pos` before geometry modifier (for `glossy` hair band).
/// 3. Geometry deformation modifier (`hairSway`, `skirtAll`, `topAll`, `topSnug`, `tieSway`, `grasp`).
/// 4. Outline extrusion along vertex normal (`pos += normalize(norm) * outline_width * ink`).
/// 5. MVP transform (`proj * view * model * vec4(pos, 1.0)`).
pub const MASCOT_WGSL: &str = r#"
struct FrameUniforms {
    view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    sway_a: mat4x4<f32>,
    sway_b: mat4x4<f32>,
    into_mat: mat4x4<f32>,
    outof_mat: mat4x4<f32>,
    legs_lap: vec4<f32>,    // xyz = legs, w = lap
    tie_chair: vec4<f32>,   // xyz = tie, w = chair
    leg_a: vec4<f32>,       // xyz = legA
    leg_b: vec4<f32>,       // xyz = legB
};

struct MaterialUniforms {
    model: mat4x4<f32>,
    // x = mode (0=none, 1=hairSway, 2=skirtAll, 3=topAll, 4=topSnug, 5=tieSway, 6=grasp)
    // y = shade (0=toon, 1=softFace, 2=gentleHair/glossy, 3=outline)
    // z = is_skinned (0 or 1)
    // w = use_face_tex (0 or 1)
    flags: vec4<u32>,
    // x = outline_width, y = encode_srgb (0 or 1), zw = unused
    params: vec4<f32>,
    fingers: mat4x4<f32>,
    thumb_base: vec4<f32>,
    thumb_tip: vec4<f32>,
    knuckles: array<vec4<f32>, 14>,
};

struct Bones {
    mats: array<mat4x4<f32>, 64>,
};

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(0) @binding(1) var<storage, read> bones: Bones;

@group(1) @binding(0) var<uniform> mat: MaterialUniforms;
@group(1) @binding(1) var face_tex: texture_2d<f32>;
@group(1) @binding(2) var face_samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) norm: vec3<f32>,
    @location(2) color: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) ink: f32,
    @location(5) joints: vec4<u32>,
    @location(6) weights: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) view_norm: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) spot: vec3<f32>,
};

fn smooth_s(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / (b - a), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn lap_cloth(turn: f32, t: f32, extra: f32, snug: bool) -> vec3<f32> {
    let s = sin(turn);
    let c = cos(turn);
    let px = sign(s) * pow(abs(s), 0.62);
    let pz = sign(c) * pow(abs(c), 0.62);
    let across_end = select(0.104, 0.082, snug);
    let across_start = select(0.072, 0.070, snug);
    let behind_end = select(0.090, 0.076, snug);
    let across = mix(across_start, across_end, smooth_s(0.0, 0.6, t));
    let behind = mix(0.066, behind_end, smooth_s(0.0, 0.7, t));
    var ahead = mix(0.284, 0.298, (t - 0.80) / 0.20);
    if (t < 0.22) {
        ahead = mix(0.070, 0.086, t / 0.22);
    } else if (t < 0.80) {
        ahead = mix(0.086, 0.284, (t - 0.22) / 0.58);
    }
    var top = mix(0.015, -0.058, (t - 0.80) / 0.20);
    if (t < 0.22) {
        top = mix(0.048, 0.024, t / 0.22);
    } else if (t < 0.80) {
        top = mix(0.024, 0.015, (t - 0.22) / 0.58);
    }
    var low = mix(0.004, -0.061, smooth_s(0.30, 0.95, t));
    if (t < 0.30) {
        low = mix(0.048, 0.004, t / 0.30);
    }
    let y = mix(low, top, smooth_s(0.50, 0.90, pz));
    let depth = select(behind, ahead, pz > 0.0);
    return vec3<f32>(px * (across + extra), y + extra * 0.7, pz * (depth + extra));
}

fn apply_skirt_sway(p_in: vec3<f32>, is_top: bool, snug: bool) -> vec3<f32> {
    var p = p_in;
    let legs = frame.legs_lap.xyz;
    let lap = frame.legs_lap.w;
    let drop = select(
        clamp(-p.y / 0.18, 0.0, 1.0),
        clamp(-(p.y + 0.02) / 0.15, 0.0, 1.0),
        is_top,
    );
    let across = smooth_s(-0.07, 0.07, p.x);
    let push = mix(legs.x, legs.y, across);
    let side = smooth_s(-0.03, 0.03, p.z);
    let slack = 0.25 * lap;
    let ahead = push * select(mix(1.0, slack, side), mix(slack, 1.0, side), push > 0.0);
    let ahead_scale = select(1.0, 1.12, is_top);
    let lap_drop_end = select(0.55, 0.72, is_top);
    p.z += ahead_scale * ahead * mix(drop, smooth_s(0.0, lap_drop_end, drop), lap);
    let x_spread = select(0.54, 0.10, snug);
    let z_spread = select(1.02, 0.20, snug);
    p.x += legs.z * drop + p.x * lap * x_spread * drop;
    if (p.z < 0.0) {
        p.z *= 1.0 + lap * z_spread * smooth_s(0.0, 0.5, drop);
    }
    p.y -= lap * 0.036 * drop * drop;
    return p;
}

struct PosNorm {
    pos: vec3<f32>,
    norm: vec3<f32>,
};

fn apply_seated(p_in: vec3<f32>, n_in: vec3<f32>, before: vec3<f32>, lift: f32, is_top: bool, uv_y: f32, snug: bool) -> PosNorm {
    var p = p_in;
    var n = n_in;
    let chair = frame.tie_chair.w;
    if (chair > 0.0) {
        let ry = before.y + lift;
        let t = clamp((0.048 - ry) / 0.215, 0.0, 1.0);
        let out_len = length(before.xz);
        let held = chair * smooth_s(0.0, 0.16, t);
        let turn = atan2(before.x, before.z);
        let extra = select(
            uv_y * 0.09,
            0.006 + clamp((out_len - 0.045 - 0.02 * t) * 0.35, 0.0, 0.012),
            is_top,
        );
        var cp = lap_cloth(turn, t, extra, snug);
        var cn = cross(
            lap_cloth(turn + 0.03, t, extra, snug) - cp,
            lap_cloth(turn, min(t + 0.02, 1.02), extra, snug) - cp,
        );
        cn = normalize(cn + vec3<f32>(0.0, 0.00000001, 0.0));
        if (dot(cn, vec3<f32>(cp.x, cp.y + 0.03, cp.z - 0.07)) < 0.0) {
            cn = -cn;
        }
        if (out_len < 0.02) {
            cp = vec3<f32>(0.0, -0.050, 0.07);
            cn = vec3<f32>(0.0, -1.0, 0.0);
        }
        cp.y -= lift;
        p = mix(p, cp, held);
        n = normalize(mix(n, cn + 0.5 * n, held * 0.8));
    }
    return PosNorm(p, n);
}

@vertex
fn vs_main(v: VsIn) -> VsOut {
    var pos = v.pos;
    var norm = v.norm;

    // 1. Skeletal skinning into `root` local space.
    if (mat.flags.z != 0u) {
        let m = bones.mats[v.joints.x] * v.weights.x
              + bones.mats[v.joints.y] * v.weights.y
              + bones.mats[v.joints.z] * v.weights.z
              + bones.mats[v.joints.w] * v.weights.w;
        pos = (m * vec4<f32>(pos, 1.0)).xyz;
        norm = (m * vec4<f32>(norm, 0.0)).xyz;
    }

    // 2. Capture spot before geometry modifiers (for glossy hair highlight).
    let spot = pos;

    // 3. Geometry modifiers.
    let mode = mat.flags.x;
    if (mode == 1u) {
        // hairSway
        let hang = clamp((0.13 - pos.y) / 0.3, 0.0, 1.2);
        let grp = i32(v.uv.y + 0.5);
        var sw = vec3<f32>(0.0);
        if (grp >= 0 && grp < 4) {
            sw = frame.sway_a[grp].xyz;
        } else if (grp >= 4 && grp < 8) {
            sw = frame.sway_b[grp - 4].xyz;
        }
        var moved = sw * hang * hang;
        moved.y += 1.4 * dot(moved.xz, moved.xz);
        pos += moved;
    } else if (mode == 2u) {
        // skirtAll
        let before = pos;
        pos = apply_skirt_sway(pos, false, false);
        let flat = pos.xz;
        let wide = length(flat);
        if (wide > 0.002) {
            let way = flat / wide;
            var reach = 0.0;
            for (var leg = 0; leg < 2; leg = leg + 1) {
                let along = select(frame.leg_b.xyz, frame.leg_a.xyz, leg == 0);
                let top = vec3<f32>(select(0.0396, -0.0396, leg == 0), -0.125, -0.0032);
                for (var k = 0; k < 6; k = k + 1) {
                    let c = top + along * (-0.028 + 0.026 * f32(k));
                    let above = max(0.0, pos.y - c.y);
                    let r = 0.041;
                    if (above < r) {
                        reach = max(reach, dot(c.xz, way) + sqrt(r * r - above * above));
                    }
                }
            }
            let push_xz = way * max(0.0, reach - dot(flat, way));
            pos.x += push_xz.x;
            pos.z += push_xz.y;
        }
        let res = apply_seated(pos, norm, before, 0.0, false, v.uv.y, false);
        pos = res.pos;
        norm = res.norm;
    } else if (mode == 3u || mode == 4u) {
        // topAll / topSnug
        let snug = mode == 4u;
        pos = (frame.into_mat * vec4<f32>(pos, 1.0)).xyz;
        norm = (frame.into_mat * vec4<f32>(norm, 0.0)).xyz;
        let before = pos;
        pos = apply_skirt_sway(pos, true, snug);
        let lap = frame.legs_lap.w;
        let flat_top = pos.xz;
        let wide_top = length(flat_top);
        if (wide_top > 0.002 && lap < 1.0) {
            let way = flat_top / wide_top;
            let here = dot(flat_top, way);
            var push = 0.0;
            for (var leg = 0; leg < 2; leg = leg + 1) {
                let along = select(frame.leg_b.xyz, frame.leg_a.xyz, leg == 0);
                let top = vec3<f32>(select(0.0396, -0.0396, leg == 0), -0.155, -0.0032);
                let swung = smooth_s(0.06, 0.24, length(along.xz));
                for (var k = 0; k < 6; k = k + 1) {
                    let c = top + along * (-0.028 + 0.026 * f32(k));
                    let above = max(0.0, pos.y - c.y);
                    let r = 0.064;
                    if (above < r) {
                        push = max(push, 0.85 * swung * (dot(c.xz, way) + sqrt(r * r - above * above) - here));
                    }
                }
            }
            let p_xz = way * push * (1.0 - lap);
            pos.x += p_xz.x;
            pos.z += p_xz.y;
        }
        pos += frame.tie_chair.xyz * v.uv.y * (1.0 - lap);
        let res = apply_seated(pos, norm, before, 0.030, true, v.uv.y, snug);
        pos = (frame.outof_mat * vec4<f32>(res.pos, 1.0)).xyz;
        norm = (frame.outof_mat * vec4<f32>(res.norm, 0.0)).xyz;
    } else if (mode == 5u) {
        // tieSway
        pos += frame.tie_chair.xyz * v.uv.y;
    } else if (mode == 6u) {
        // grasp (per-vertex finger/thumb articulation)
        let digit = i32(v.uv.y + 0.5);
        if (digit > 0) {
            var k0 = mat.knuckles[12].xyz;
            var k1 = mat.knuckles[13].xyz;
            var k2 = k1;
            if (digit == 1) { k0 = mat.knuckles[0].xyz; k1 = mat.knuckles[1].xyz; k2 = mat.knuckles[2].xyz; }
            if (digit == 2) { k0 = mat.knuckles[3].xyz; k1 = mat.knuckles[4].xyz; k2 = mat.knuckles[5].xyz; }
            if (digit == 3) { k0 = mat.knuckles[6].xyz; k1 = mat.knuckles[7].xyz; k2 = mat.knuckles[8].xyz; }
            if (digit == 4) { k0 = mat.knuckles[9].xyz; k1 = mat.knuckles[10].xyz; k2 = mat.knuckles[11].xyz; }
            let y = pos.y;
            let near = vec3<f32>(
                smooth_s(0.004, -0.004, y - k0.y),
                smooth_s(0.0035, -0.0035, y - k1.y),
                smooth_s(0.003, -0.003, y - k2.y),
            );
            var fp = pos;
            var fn_ = norm;
            if (digit < 5) {
                let f = mat.fingers[digit - 1];
                let turn = f.xyz * near;
                var c = cos(turn.z); var s = sin(turn.z);
                var d = fp - k2;
                fp = k2 + vec3<f32>(d.x * c - d.y * s, d.x * s + d.y * c, d.z);
                fn_ = vec3<f32>(fn_.x * c - fn_.y * s, fn_.x * s + fn_.y * c, fn_.z);
                c = cos(turn.y); s = sin(turn.y);
                d = fp - k1;
                fp = k1 + vec3<f32>(d.x * c - d.y * s, d.x * s + d.y * c, d.z);
                fn_ = vec3<f32>(fn_.x * c - fn_.y * s, fn_.x * s + fn_.y * c, fn_.z);
                c = cos(turn.x); s = sin(turn.x);
                d = fp - k0;
                d = vec3<f32>(d.x * c - d.y * s, d.x * s + d.y * c, d.z);
                fn_ = vec3<f32>(fn_.x * c - fn_.y * s, fn_.x * s + fn_.y * c, fn_.z);
                c = cos(f.w * near.x); s = sin(f.w * near.x);
                fp = k0 + vec3<f32>(d.x, d.y * c - d.z * s, d.y * s + d.z * c);
                fn_ = vec3<f32>(fn_.x, fn_.y * c - fn_.z * s, fn_.y * s + fn_.z * c);
            } else {
                var q = normalize(mix(vec4<f32>(0.0, 0.0, 0.0, 1.0), mat.thumb_tip, near.y));
                var d = fp - k1;
                fp = k1 + d + 2.0 * cross(q.xyz, cross(q.xyz, d) + q.w * d);
                fn_ = fn_ + 2.0 * cross(q.xyz, cross(q.xyz, fn_) + q.w * fn_);
                q = normalize(mix(vec4<f32>(0.0, 0.0, 0.0, 1.0), mat.thumb_base, near.x));
                d = fp - k0;
                fp = k0 + d + 2.0 * cross(q.xyz, cross(q.xyz, d) + q.w * d);
                fn_ = fn_ + 2.0 * cross(q.xyz, cross(q.xyz, fn_) + q.w * fn_);
            }
            pos = fp;
            norm = normalize(fn_);
        }
    }

    // 4. Outline extrusion.
    let norm_len = length(norm);
    let n_safe = select(vec3<f32>(0.0, 1.0, 0.0), norm / norm_len, norm_len > 1e-8);
    if (mat.flags.y == 3u) {
        pos += n_safe * mat.params.x * v.ink;
    }

    // 5. Transform to clip & view space.
    let world_pos = mat.model * vec4<f32>(pos, 1.0);
    let view_norm = normalize((frame.view * mat.model * vec4<f32>(n_safe, 0.0)).xyz);
    var out: VsOut;
    out.clip_pos = frame.view_proj * world_pos;
    out.view_norm = view_norm;
    out.color = v.color;
    out.uv = v.uv;
    out.spot = spot;
    return out;
}

@fragment
fn fs_main(in: VsOut, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    var rgb = in.color;
    let shade = mat.flags.y;
    if (shade == 4u) {
        let tex = textureSample(face_tex, face_samp, in.uv);
        return vec4<f32>(clamp(rgb * tex.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), tex.a * mat.params.y);
    }
    if (mat.flags.w != 0u) {
        rgb = rgb * textureSample(face_tex, face_samp, in.uv).rgb;
    }
    if (shade == 3u) {
        // Outline: deep shade of whatever it surrounds.
        let pale = dot(rgb, vec3<f32>(0.3, 0.6, 0.1));
        rgb *= mix(vec3<f32>(1.0), vec3<f32>(1.0, 0.62, 0.52), smooth_s(0.35, 0.80, pale));
        rgb = vec3<f32>(0.006, 0.004, 0.004) + rgb * 0.15 / (1.0 + 1.6 * pale);
    } else {
        let n_raw = select(-in.view_norm, in.view_norm, front_facing);
        let n = normalize(n_raw);
        let soft = shade == 1u;
        let gentle = shade == 2u;
        let light_dir = normalize(select(vec3<f32>(-0.35, 0.5, 0.62), vec3<f32>(-0.1, 0.12, 0.9), soft));
        let bias = select(0.0, 0.12, soft);
        let edge_lo = select(-0.32, -0.75, gentle);
        let edge_hi = select(0.22, 0.25, gentle);
        let shade_col = select(vec3<f32>(0.66, 0.64, 0.70), vec3<f32>(0.76, 0.74, 0.77), gentle);
        let lit = smooth_s(edge_lo, edge_hi, dot(n, light_dir) + bias);
        rgb *= mix(shade_col, vec3<f32>(1.0), lit);

        if (gentle) {
            let p = in.spot;
            let turn = atan2(p.x, p.z + 0.008);
            let facing = smooth_s(0.35, 0.95, n.z);
            let comb = 0.5 * sin(turn * 19.0) + 0.3 * sin(turn * 43.0 + 1.3) + 0.2 * sin(turn * 97.0 + 0.4);
            let high = 0.187 + 0.005 * comb;
            let low = 0.160 - 0.010 * comb;
            let band = smooth_s(low - 0.007, low + 0.007, p.y) * (1.0 - smooth_s(high - 0.004, high + 0.004, p.y));
            let lower = smooth_s(0.012, 0.030, p.y + 0.010 * comb) * (1.0 - smooth_s(0.040, 0.058, p.y + 0.008 * comb));
            let crown = smooth_s(0.180, 0.245, p.y);
            rgb *= mix(vec3<f32>(1.0), vec3<f32>(0.60, 0.57, 0.62), crown);
            let shine = (band + lower * 0.35) * facing * (0.80 + 0.20 * comb);
            let base = rgb;
            rgb = mix(base, min(base * 1.85 + 0.035, mix(base, vec3<f32>(1.0), 0.50)), shine);
        }
    }
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

/// Blits the single-sample resolved sRGB/linear 3D mascot texture into Rune's UI pass
/// at `El::effect(MASCOT_SLOT)` with premultiplied alpha blending.
pub const BLIT_WGSL: &str = r#"
struct Place {
    rect: vec4<f32>,
    viewport: vec2<f32>,
    encoded: f32,
    pad: f32,
};

@group(0) @binding(0) var<uniform> place: Place;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var filtering: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let corner = vec2<f32>(f32(i & 1u), f32(i >> 1u));
    let at = (place.rect.xy + corner * place.rect.zw) / place.viewport * 2.0 - 1.0;
    return Out(vec4<f32>(at.x, -at.y, 0.0, 1.0), corner);
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let s = textureSample(image, filtering, in.uv);
    // Input texture is Rgba8UnormSrgb, so sampling returns linear premultiplied RGB.
    // Unpremultiply before sRGB encoding so MSAA edge alpha blends without dark/bright fringes.
    let straight = s.rgb / max(s.a, 1e-5);
    let rgb = select(s.rgb, linear_to_srgb(straight) * s.a, place.encoded > 0.5);
    return vec4<f32>(rgb, s.a);
}
"#;
