//! The drone: the Autel EVO Max 4T model (`assets/evo_max_4t.glb`) rendered in 3D, a
//! [`Route`] on screen and a [`Flight`] along it. Drones are the brand's accent ("droonit"
//! in the guide).
//!
//! The model is drawn into a square image seen from above at three quarters, so it sits on
//! the flat HUD like a drone filmed from a higher one. A [`Flight`] moves it like a real
//! multirotor: no dead stops, its nose along its travel, leaning into acceleration and
//! banking with the sideways force of a turn. [`Drone::shared`] loads it once.
use crate::hud::GLOW;
use fframes::Svgr;
use fframes::three_d::{
    Bloom, Camera, Environment, Geometry, Light, Material, Model, NodeId, Quat, Renderer, Rgb,
    Scene, ToneMapping, Vec3, euler, vec3,
};
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub type Pt = (f32, f32);

const MODEL: &[u8] = include_bytes!("../../assets/evo_max_4t.glb");
const PROPS: [&str; 4] = ["Prop_FL", "Prop_FR", "Prop_RL", "Prop_RR"];
const LEDS: [&str; 4] = ["LED_FL", "LED_FR", "LED_RL", "LED_RR"];
/// Size of the rendered square image, px, for 1080p output ([`Drone::shared`]); a 4K video
/// renders twice as large ([`Drone::shared_4k`]).
const RENDER_PX: u32 = 768;
/// The camera looks down at the drone from this angle above the horizon, degrees.
const VIEW_ELEVATION: f32 = 58.;
const VIEW_DISTANCE: f32 = 2.3;
/// Share of the image the drone spans when level (about 0.75 m across the props).
pub const SPAN: f32 = 0.56;
/// Propeller turn per second, radians: 200 degrees per frame at 30 fps. A two-blade prop
/// looks the same every 180 degrees, so the eye reads a steady 20 degrees per frame forward
/// instead of a strobing stutter.
const PROP_SPEED: f32 = 200. * 30. * TAU / 360.;

/// How the drone sits in the air.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    /// Direction of travel on screen (x right, y down); the nose points along it.
    pub heading: Pt,
    /// Nose down, radians (forward speed).
    pub pitch: f32,
    /// Right side down, radians (a right turn).
    pub roll: f32,
}

impl Pose {
    /// Level, nose up the screen.
    pub const LEVEL: Pose = Pose { heading: (0., -1.), pitch: 0., roll: 0. };

}

pub struct Drone {
    scene: Scene,
    root: NodeId,
    /// Each propeller and the point it turns around.
    props: Vec<(NodeId, Vec3)>,
    renderer: Renderer,
}

impl std::fmt::Debug for Drone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Drone").finish()
    }
}

impl Drone {
    /// The drone, loaded and lit once for the whole program, rendered for 1080p output.
    pub fn shared() -> &'static Drone {
        static DRONE: OnceLock<Drone> = OnceLock::new();
        DRONE.get_or_init(|| Drone::new(RENDER_PX))
    }

    /// The same drone rendered at twice the resolution, for a video whose SVG units are
    /// scaled 2x into the frame (4K).
    pub fn shared_4k() -> &'static Drone {
        static DRONE: OnceLock<Drone> = OnceLock::new();
        DRONE.get_or_init(|| Drone::new(2 * RENDER_PX))
    }

    fn new(px: u32) -> Self {
        let mut scene = Scene::new().environment(Environment::studio().intensity(0.55));
        let model = Model::from_gltf(&with_scene_nodes(MODEL)).expect("assets/evo_max_4t.glb is a valid glTF file");
        let instance = model.add_to(&mut scene, None);

        let mut props = Vec::new();
        for name in PROPS {
            let Some(id) = instance.find(&scene, name) else { continue };
            let pivot = scene.bounds(id).center();
            props.push((id, pivot));
            // A faint disc where the blades blur, as the eye sees a spinning propeller.
            let disc = Geometry::circle(0.15, 48).rotate_x(-std::f32::consts::FRAC_PI_2);
            let blur = Material::unlit(0x9aa3ad).opacity(0.07).transparent();
            scene.add_to(instance.root, fframes::three_d::Node::mesh(disc, blur).with_position(pivot + vec3(0., 0.004, 0.)).shadows(false, false));
        }
        // The navigation lights glow (bloom picks up emissive light above 1).
        for name in LEDS {
            if let Some(material) = scene.find_mut(name).and_then(|n| n.material_mut()) {
                material.emissive_intensity = 6.;
            }
        }

        // A white key from above and the brand's cyan as a rim light from behind.
        scene.add(fframes::three_d::Node::light(Light::sun(Rgb::WHITE, 2.4, vec3(1.2, 4.0, 2.0))));
        scene.add(fframes::three_d::Node::light(Light::directional(Rgb::hex(0x00d2ff), 2.2, vec3(-1.5, 0.6, -2.0))));

        let renderer = Renderer::new(px, px)
            .tone_mapping(ToneMapping::Aces)
            .exposure(1.05)
            .bloom(Bloom { strength: 0.6, ..Bloom::default() });
        Self { scene, root: instance.root, props, renderer }
    }

    /// The drone at screen position `pos`, drawn into a square `size` px across (the drone
    /// spans about [`SPAN`] of it). `t` spins the propellers and bobs it gently.
    pub fn svg<'a>(&self, t: f32, pos: Pt, size: f32, pose: Pose, opacity: f32) -> Svgr<'a> {
        if opacity <= 0.001 || size < 1. {
            return Svgr::empty();
        }
        let mut scene = self.scene.clone();

        // Screen right is world +X and screen down is world +Z (the camera looks from +Z),
        // so the nose (-Z in the model) turns to the heading with this yaw.
        let yaw = (-pose.heading.0).atan2(-pose.heading.1);
        let hover = 0.008 * (t * 2.6).sin();
        let tilt: Quat = Quat::from_rotation_y(yaw) * euler(-pose.pitch, 0., -pose.roll);
        scene[self.root].rotation = tilt;
        scene[self.root].position = vec3(0., hover, 0.);

        for (i, (id, pivot)) in self.props.iter().enumerate() {
            // Diagonal pairs turn the same way, like on the real airframe.
            let dir = if i == 0 || i == 3 { 1. } else { -1. };
            let spin = Quat::from_rotation_y(dir * (t * PROP_SPEED + i as f32 * 0.9));
            scene[*id].rotation = spin;
            scene[*id].position = *pivot - spin * *pivot;
        }

        let camera = Camera::perspective(30.).orbit(vec3(0., 0.07, 0.), VIEW_DISTANCE, 0., VIEW_ELEVATION);
        let image = self.renderer.render(&scene, &camera);

        // A soft shadow on the "ground" below, offset like the light comes from the top left
        // (the blur is the HUD's glow filter).
        let (x, y) = pos;
        let shadow_r = size * SPAN * 0.3;
        fframes::svgr!(
            <g opacity={opacity}>
                <ellipse cx={x + size * 0.06} cy={y + size * 0.14} rx={shadow_r} ry={shadow_r * 0.7} fill="#000000" opacity="0.5" filter={GLOW} />
                <image href={image.href()} x={x - size / 2.} y={y - size / 2.} width={size} height={size} />
            </g>
        )
    }
}

/// A flight route of cubic Bézier segments, measured once so it can be flown at a given
/// distance and the flown part drawn as a growing line. Node `k` is where segment `k`
/// starts (node 0 the start of the route, node `len` its end).
pub struct Route {
    segments: Vec<[Pt; 4]>,
    /// SVG path data of the whole route.
    pub d: String,
    /// Total length, px.
    pub length: f32,
    /// Cumulative length at each sample; sample `j` is at route parameter `j / SAMPLES`.
    lengths: Vec<f32>,
}

const SAMPLES: usize = 200;

impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Route").field("segments", &self.segments.len()).finish()
    }
}

impl Route {
    /// Each segment is start, control 1, control 2, end; a segment starts where the
    /// previous one ends.
    pub fn new(segments: &[[Pt; 4]]) -> Self {
        let mut d = format!("M{} {}", segments[0][0].0, segments[0][0].1);
        let mut lengths = vec![0.];
        let mut total = 0.;
        for s in segments {
            d += &format!("C{} {} {} {} {} {}", s[1].0, s[1].1, s[2].0, s[2].1, s[3].0, s[3].1);
            let mut prev = s[0];
            for i in 1..=SAMPLES {
                let p = bezier(s, i as f32 / SAMPLES as f32);
                total += ((p.0 - prev.0).powi(2) + (p.1 - prev.1).powi(2)).sqrt();
                lengths.push(total);
                prev = p;
            }
        }
        Self { segments: segments.to_vec(), d, length: total, lengths }
    }

    pub fn len(&self) -> usize {
        self.segments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Distance along the route to node `node`, px.
    pub fn node_distance(&self, node: usize) -> f32 {
        self.lengths[(node * SAMPLES).min(self.lengths.len() - 1)]
    }

    /// Segment and Bézier parameter at distance `s`.
    fn locate(&self, s: f32) -> (usize, f32) {
        let s = s.clamp(0., self.length);
        let j = self.lengths.partition_point(|l| *l < s).clamp(1, self.lengths.len() - 1);
        let (l0, l1) = (self.lengths[j - 1], self.lengths[j]);
        let frac = if l1 > l0 { (s - l0) / (l1 - l0) } else { 0. };
        let u = (j - 1) as f32 / SAMPLES as f32 + frac / SAMPLES as f32;
        let seg = (u.floor() as usize).min(self.segments.len() - 1);
        (seg, (u - seg as f32).clamp(0., 1.))
    }

    /// The point at distance `s` along the route.
    pub fn point_at(&self, s: f32) -> Pt {
        let (seg, f) = self.locate(s);
        bezier(&self.segments[seg], f)
    }

    /// Unit direction of the route at distance `s`.
    pub fn direction_at(&self, s: f32) -> Pt {
        let (seg, f) = self.locate(s);
        let t = tangent(&self.segments[seg], f);
        let n = (t.0 * t.0 + t.1 * t.1).sqrt().max(1e-3);
        (t.0 / n, t.1 / n)
    }
}

/// A flight along a [`Route`]. The distance flown is one smooth curve (cubic Hermite)
/// through keys of time, route node and speed there, so the speed never jumps and the drone
/// passes waypoints instead of stopping dead. A slow drift keeps it alive at low speed.
pub struct Flight {
    pub route: Route,
    /// Time (s), distance (px) and speed (px/s) at each key.
    keys: Vec<(f32, f32, f32)>,
    /// Hover drift amplitude, px.
    drift: f32,
}

impl std::fmt::Debug for Flight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flight").field("keys", &self.keys).finish()
    }
}

/// How far around a moment the motion is measured for the pose, s. Wide enough to smooth
/// the change of acceleration at a key, short enough that braking still shows.
const POSE_WINDOW: f32 = 0.12;

impl Flight {
    /// `keys` are (time in seconds, route node, speed there in px/s), in time order.
    /// Before the first key the drone holds the first node, after the last the last one.
    pub fn new(route: Route, keys: &[(f32, usize, f32)], drift: f32) -> Self {
        let keys = keys.iter().map(|(t, node, v)| (*t, route.node_distance(*node), *v)).collect();
        Self { route, keys, drift }
    }

    /// Distance flown at `t`, px.
    pub fn distance(&self, t: f32) -> f32 {
        let k = &self.keys;
        let (first, last) = (k[0], k[k.len() - 1]);
        if t <= first.0 {
            return first.1;
        }
        if t >= last.0 {
            return last.1;
        }
        let i = k.iter().rposition(|key| key.0 <= t).unwrap_or(0).min(k.len() - 2);
        let ((t0, s0, v0), (t1, s1, v1)) = (k[i], k[i + 1]);
        let dt = t1 - t0;
        let x = (t - t0) / dt;
        let (x2, x3) = (x * x, x * x * x);
        (2. * x3 - 3. * x2 + 1.) * s0
            + (x3 - 2. * x2 + x) * dt * v0
            + (-2. * x3 + 3. * x2) * s1
            + (x3 - x2) * dt * v1
    }

    /// Screen position at `t`: on the route plus the hover drift.
    pub fn position(&self, t: f32) -> Pt {
        let (x, y) = self.route.point_at(self.distance(t));
        let a = self.drift;
        (x + a * (t * 1.9).sin(), y + a * 0.8 * (t * 2.6 + 1.3).sin())
    }

    /// How the drone sits at `t`, from its motion around `t`: the nose along its travel
    /// (along the route when it hardly moves), leaning forward with speed and acceleration,
    /// back when it brakes, banked by the sideways acceleration of a turn.
    pub fn pose(&self, t: f32) -> Pose {
        let w = POSE_WINDOW;
        let (p0, p1, p2) = (self.position(t - w), self.position(t), self.position(t + w));
        let v = ((p2.0 - p0.0) / (2. * w), (p2.1 - p0.1) / (2. * w));
        let a = ((p2.0 - 2. * p1.0 + p0.0) / (w * w), (p2.1 - 2. * p1.1 + p0.1) / (w * w));
        let speed = (v.0 * v.0 + v.1 * v.1).sqrt();

        // The nose follows the travel averaged over half a second (weighted by speed), so
        // it turns at a believable rate instead of snapping to every change of direction.
        let mut travel = (0., 0.);
        for o in [-0.24_f32, -0.12, 0., 0.12, 0.24] {
            let (a0, a1) = (self.position(t + o - 0.04), self.position(t + o + 0.04));
            travel = (travel.0 + a1.0 - a0.0, travel.1 + a1.1 - a0.1);
        }
        let travel_len = (travel.0 * travel.0 + travel.1 * travel.1).sqrt();

        // Blend from the route's direction (hovering) to the direction of travel.
        let along = self.route.direction_at(self.distance(t));
        let k = ((speed - 20.) / 60.).clamp(0., 1.);
        let (vx, vy) = if travel_len > 1e-3 { (travel.0 / travel_len, travel.1 / travel_len) } else { along };
        let h = (along.0 + (vx - along.0) * k, along.1 + (vy - along.1) * k);
        let n = (h.0 * h.0 + h.1 * h.1).sqrt().max(1e-3);
        let heading = (h.0 / n, h.1 / n);

        // Forward and sideways (to the right of the heading; screen y is down) acceleration.
        let forward = a.0 * heading.0 + a.1 * heading.1;
        let sideways = heading.0 * a.1 - heading.1 * a.0;
        Pose {
            heading,
            pitch: (0.00022 * speed + 0.00012 * forward).clamp(-0.3, 0.38),
            roll: (0.00016 * sideways).clamp(-0.42, 0.42),
        }
    }
}

fn bezier(s: &[Pt; 4], t: f32) -> Pt {
    let u = 1. - t;
    let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
    (
        a * s[0].0 + b * s[1].0 + c * s[2].0 + d * s[3].0,
        a * s[0].1 + b * s[1].1 + c * s[2].1 + d * s[3].1,
    )
}

fn tangent(s: &[Pt; 4], t: f32) -> Pt {
    let u = 1. - t;
    (
        3. * u * u * (s[1].0 - s[0].0) + 6. * u * t * (s[2].0 - s[1].0) + 3. * t * t * (s[3].0 - s[2].0),
        3. * u * u * (s[1].1 - s[0].1) + 6. * u * t * (s[2].1 - s[1].1) + 3. * t * t * (s[3].1 - s[2].1),
    )
}

/// The model file as fframes can load it. Blender also exported its empty default scene,
/// `{"name":"Scene"}`, and the glTF loader requires every scene to list its nodes: give each
/// scene without a node list an empty one. The file itself is left as it was exported.
fn with_scene_nodes(glb: &[u8]) -> Vec<u8> {
    let word = |at: usize| u32::from_le_bytes([glb[at], glb[at + 1], glb[at + 2], glb[at + 3]]) as usize;
    let json_len = word(12);
    let Ok(json) = std::str::from_utf8(&glb[20..20 + json_len]) else { return glb.to_vec() };
    let Some(start) = json.find("\"scenes\":[").map(|i| i + "\"scenes\":[".len()) else {
        return glb.to_vec();
    };
    // Rewrite the top-level objects of the scenes array.
    let mut fixed = String::with_capacity(json.len() + 32);
    fixed.push_str(&json[..start]);
    let (mut depth, mut object_start, mut end) = (0, start, json.len());
    for (i, c) in json[start..].char_indices().map(|(i, c)| (i + start, c)) {
        match c {
            '{' => {
                if depth == 0 {
                    object_start = i;
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let object = &json[object_start..=i];
                    if object.contains("\"nodes\"") {
                        fixed.push_str(object);
                    } else {
                        fixed.push_str("{\"nodes\":[],");
                        fixed.push_str(&object[1..]);
                    }
                }
            }
            ']' if depth == 0 => {
                end = i;
                break;
            }
            ',' if depth == 0 => fixed.push(','),
            _ => {}
        }
    }
    fixed.push_str(&json[end..]);
    while fixed.len() % 4 != 0 {
        fixed.push(' ');
    }

    let rest = &glb[20 + json_len..];
    let total = 12 + 8 + fixed.len() + rest.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&glb[0..8]); // magic and version
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(fixed.len() as u32).to_le_bytes());
    out.extend_from_slice(&glb[16..20]); // chunk type JSON
    out.extend_from_slice(fixed.as_bytes());
    out.extend_from_slice(rest);
    out
}
