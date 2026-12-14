use crate::{
    Document, Editor,
    document::{Layer, Mark},
    features::{Camera, Folder, Perspective},
    shared::SharedVec,
};
use eframe::egui::{self, Pos2, Vec2};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Curve {
    #[serde(skip_serializing_if = "SharedVec::is_empty")]
    pub(crate) absolute: SharedVec<crate::property_channels::Channel>,
    #[serde(
        default = "absolute_span",
        skip_serializing_if = "default_absolute_span"
    )]
    pub(crate) absolute_span: usize,
    pub pace: [f32; 2],
    pub ease: [[f32; 2]; 2],
    pub path: [[f32; 2]; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timing: Option<Vec<[f32; 2]>>,
    #[serde(skip_serializing_if = "channels_empty")]
    pub channels: Channels,
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Channels(Option<std::sync::Arc<[Option<ChannelCurve>; 5]>>);
impl std::ops::Deref for Channels {
    type Target = [Option<ChannelCurve>; 5];
    fn deref(&self) -> &Self::Target {
        static EMPTY: [Option<ChannelCurve>; 5] = [None, None, None, None, None];
        self.0.as_deref().unwrap_or(&EMPTY)
    }
}
impl std::ops::DerefMut for Channels {
    fn deref_mut(&mut self) -> &mut Self::Target {
        std::sync::Arc::make_mut(
            self.0
                .get_or_insert_with(|| std::sync::Arc::new(Default::default())),
        )
    }
}
fn default_absolute_span(value: &usize) -> bool {
    *value == absolute_span()
}
fn absolute_span() -> usize {
    1001
}
fn channels_empty(channels: &Channels) -> bool {
    channels.iter().all(Option::is_none)
}
/// Scalar channel timing, without recursive curves or document references.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChannelCurve {
    pace: [f32; 2],
    ease: [[f32; 2]; 2],
    timing: Option<Vec<[f32; 2]>>,
}
impl ChannelCurve {
    fn from_curve(curve: &Curve) -> Self {
        Self {
            pace: curve.pace,
            ease: curve.ease,
            timing: curve.timing.clone(),
        }
    }
    fn curve(&self) -> Curve {
        Curve {
            pace: self.pace,
            ease: self.ease,
            timing: self.timing.clone(),
            ..Default::default()
        }
    }
    fn sample(&self, t: f32) -> f32 {
        let base = Curve {
            pace: self.pace,
            ease: self.ease,
            ..Default::default()
        };
        self.timing
            .as_ref()
            .map_or_else(|| base.time(t), |points| base.direct_time(t, points))
    }
}
impl Default for Curve {
    fn default() -> Self {
        Self {
            absolute: Default::default(),
            absolute_span: 1001,
            pace: [1. / 3., 1. / 3.],
            ease: [[1. / 3., 1. / 3.], [2. / 3., 2. / 3.]],
            path: [[0., 0.], [0., 0.]],
            timing: None,
            channels: Default::default(),
        }
    }
}
impl Curve {
    pub(crate) fn value(&self, property: usize, t: f32, fallback: f32) -> f32 {
        self.absolute
            .iter()
            .find(|c| c.property == property)
            .and_then(|c| {
                c.sample((t.max(0.) * self.absolute_span.saturating_sub(1) as f32).round() as usize)
            })
            .unwrap_or(fallback)
    }
    #[cfg(test)]
    pub fn channel_time(&self, channel: usize, t: f32) -> f32 {
        self.channels
            .get(channel)
            .and_then(Option::as_ref)
            .map_or_else(|| self.time(t), |curve| curve.sample(t))
    }
    pub fn channel_time_or(&self, channel: usize, t: f32, shared: f32) -> f32 {
        self.channels
            .get(channel)
            .and_then(Option::as_ref)
            .map_or(shared, |curve| curve.sample(t))
    }
    pub fn channel_point(&self, a: Pos2, b: Pos2, raw_t: f32) -> Pos2 {
        self.channel_point_at(a, b, raw_t, self.time(raw_t))
    }
    pub fn channel_point_at(&self, a: Pos2, b: Pos2, raw_t: f32, shared: f32) -> Pos2 {
        let p = self.timed_point(a, b, raw_t, shared);
        Pos2::new(self.value(0, raw_t, p.x), self.value(1, raw_t, p.y))
    }
    fn timed_point(&self, a: Pos2, b: Pos2, raw_t: f32, shared: f32) -> Pos2 {
        Pos2::new(
            self.point(a, b, self.channel_time_or(0, raw_t, shared)).x,
            self.point(a, b, self.channel_time_or(1, raw_t, shared)).y,
        )
    }

    pub fn time(&self, t: f32) -> f32 {
        if let Some(points) = &self.timing {
            return self.direct_time(t, points);
        }
        let t = self.ease_time(t);
        3. * (1. - t).powi(2) * t * self.pace[0]
            + 3. * (1. - t) * t * t * (1. - self.pace[1])
            + t * t * t
    }

    /// Explicit graph editing uses a monotone Hermite curve. Old documents keep
    /// their original composed easing until the timing curve is edited.
    pub fn edit_timing(&mut self) {
        if self.timing.is_none() {
            let points = if self.ease != Self::default().ease {
                (1..8)
                    .map(|i| {
                        let x = i as f32 / 8.;
                        [x, self.time(x).clamp(0., 1.)]
                    })
                    .collect()
            } else {
                Vec::new()
            };
            self.timing = Some(points);
        }
    }
    fn direct_time(&self, t: f32, points: &[[f32; 2]]) -> f32 {
        let t = t.clamp(0., 1.);
        let n = points.len() + 2;
        let point = |i: usize| {
            if i == 0 {
                [0., 0.]
            } else if i == n - 1 {
                [1., 1.]
            } else {
                points[i - 1]
            }
        };
        let secant = |i: usize| {
            let a = point(i);
            let b = point(i + 1);
            (b[1] - a[1]) / (b[0] - a[0]).max(1e-6)
        };
        let tangent = |i: usize| {
            if i == 0 {
                return self.pace[0] * 3.;
            }
            if i == n - 1 {
                return self.pace[1] * 3.;
            }
            let (left, right) = (secant(i - 1), secant(i));
            if left <= 0. || right <= 0. {
                return 0.;
            }
            let h0 = point(i)[0] - point(i - 1)[0];
            let h1 = point(i + 1)[0] - point(i)[0];
            let (w0, w1) = (2. * h1 + h0, h1 + 2. * h0);
            (w0 + w1) / (w0 / left + w1 / right)
        };
        let i = (0..n - 1).find(|&i| t <= point(i + 1)[0]).unwrap_or(n - 2);
        let (a, b) = (point(i), point(i + 1));
        let h = b[0] - a[0];
        // Limit each shared tangent using both adjacent segments, so the
        // derivative stays continuous when a point is pulled near a flat section.
        let limited = |index: usize| {
            let mut factor = 1.0_f32;
            for segment in [index.checked_sub(1), (index + 1 < n).then_some(index)]
                .into_iter()
                .flatten()
            {
                let slope = secant(segment);
                if slope <= 1e-6 {
                    return 0.;
                }
                let norm = ((tangent(segment) / slope).powi(2)
                    + (tangent(segment + 1) / slope).powi(2))
                .sqrt();
                if norm > 3. {
                    factor = factor.min(3. / norm);
                }
            }
            tangent(index) * factor
        };
        let (m0, m1) = (limited(i), limited(i + 1));
        let u = ((t - a[0]) / h.max(1e-6)).clamp(0., 1.);
        ((2. * u.powi(3) - 3. * u * u + 1.) * a[1]
            + (u.powi(3) - 2. * u * u + u) * h * m0
            + (-2. * u.powi(3) + 3. * u * u) * b[1]
            + (u.powi(3) - u * u) * h * m1)
            .clamp(a[1], b[1])
    }
    fn ease_time(&self, t: f32) -> f32 {
        if self.ease[0][0] == self.ease[0][1] && self.ease[1][0] == self.ease[1][1] {
            return t.clamp(0., 1.);
        }
        if t <= 0. {
            return 0.;
        }
        if t >= 1. {
            return 1.;
        }
        let cubic = |t: f32, a: f32, b: f32| {
            3. * (1. - t).powi(2) * t * a + 3. * (1. - t) * t * t * b + t * t * t
        };
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..18 {
            let mid = (lo + hi) / 2.;
            if cubic(mid, self.ease[0][0], self.ease[1][0]) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        cubic((lo + hi) / 2., self.ease[0][1], self.ease[1][1])
    }

    pub fn bend_path(&mut self, t: f32, delta: Vec2, original: [[f32; 2]; 2]) {
        let t = t.clamp(0.02, 0.98);
        let w0 = 3. * (1. - t).powi(2) * t;
        let w1 = 3. * (1. - t) * t * t;
        let sum = w0 * w0 + w1 * w1;
        for (i, weight) in [w0, w1].into_iter().enumerate() {
            self.path[i] = std::array::from_fn(|axis| {
                (original[i][axis] + delta[axis] * weight / sum).clamp(-1e6, 1e6)
            });
        }
    }
    pub fn point(&self, a: Pos2, b: Pos2, t: f32) -> Pos2 {
        let p = a + (b - a) / 3. + crate::vector::pos(self.path[0]).to_vec2();
        let q = a + (b - a) * 2. / 3. + crate::vector::pos(self.path[1]).to_vec2();
        a + (p - a) * (3. * (1. - t).powi(2) * t)
            + (q - a) * (3. * (1. - t) * t * t)
            + (b - a) * (t * t * t)
    }
    pub fn valid(&self) -> bool {
        if self.absolute_span < 2
            || self.absolute_span > 10000
            || self.absolute.len() > 512
            || self.absolute.iter().any(|c| !c.valid())
        {
            return false;
        }
        self.channels
            .iter()
            .flatten()
            .all(|channel| channel.curve().valid())
            && self.timing.as_ref().is_none_or(|points| {
                points.len() <= 32
                    && points.iter().all(|p| {
                        p.iter().all(|v| v.is_finite())
                            && p[0] > 0.
                            && p[0] < 1.
                            && (0. ..=1.).contains(&p[1])
                    })
                    && points
                        .windows(2)
                        .all(|p| p[0][0] < p[1][0] && p[0][1] <= p[1][1])
            })
            && self
                .pace
                .iter()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v))
            && self
                .ease
                .iter()
                .flatten()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v))
            && self
                .path
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() < 1e7)
    }
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Tween {
    pub start: usize,
    pub end: usize,
    pub curve: Curve,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shape: bool,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraKey {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optics: Option<crate::depth::Optics>,
    pub frame: usize,
    pub center: [f32; 2],
    pub zoom: f32,
    pub angle: f32,
}
impl CameraKey {
    pub fn optics(&self, camera: &Camera) -> crate::depth::Optics {
        self.optics.clone().unwrap_or_else(|| camera.optics.clone())
    }
}
pub fn camera_optics(camera: &Camera, frame: usize) -> crate::depth::Optics {
    camera_at(camera, frame).optics(camera)
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraAnimation {
    pub keys: SharedVec<CameraKey>,
    pub curve: Curve,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default)]
    pub markers: SharedVec<crate::dialogue::Marker>,
    #[serde(default)]
    pub tags: SharedVec<crate::dialogue::Tag>,
    #[serde(default)]
    pub(crate) media_tracks: SharedVec<crate::media::Track>,
    #[serde(default)]
    pub rig: crate::rig::Rig,
    pub id: u64,
    pub name: String,
    pub layers: SharedVec<Layer>,
    pub folders: SharedVec<Folder>,
    pub cameras: SharedVec<Camera>,
    pub perspective: Perspective,
}
#[derive(Clone, Copy)]
pub struct MotionBend {
    pub layer: usize,
    pub span: usize,
    pub start: Pos2,
    pub original: [[f32; 2]; 2],
    pub t: f32,
}
#[derive(Default)]
pub struct State {
    shape_diagnostic: Option<(usize, usize, usize)>,
    pub(crate) tween_drag: Option<crate::tween_edit::Drag>,
    pub clock: usize,
    pub(crate) annotation: Option<crate::dialogue::Draft>,
    pub(crate) loop_tag: bool,
    pub(crate) selected_tag: Option<u64>,
    pub(crate) tag_drag: Option<crate::dialogue::TagDrag>,
    pub(crate) space_press: Option<(f64, bool)>,
    pub(crate) exposure_sheet: bool,
    pub(crate) graph_open: bool,
    pub(crate) graph_values: bool,
    graph_selected: usize,
    graph_channel: Option<usize>,
    graph_handle: Option<usize>,
    graph_transaction: bool,
    pub(crate) rig_channels_open: bool,
    pub(crate) frame_workflow: crate::frame_workflow::State,
    pub scenes_open: bool,
    pub(crate) storyboard_open: bool,
    pub scene_rename: Option<u64>,
    pub scene_delete: Option<u64>,
    pub scene_drag: Option<usize>,
    pub play_all: bool,
    pub picker: Option<(usize, usize, usize)>,
    pub stop: usize,
    pub gradient_drag: Option<usize>,
    pub ease_handle: Option<usize>,
    pub path_handle: Option<usize>,
    pub path_bend: Option<MotionBend>,
    pub timing_transaction: bool,
    pub camera_mode: usize,
    pub thumbnail_cache: crate::paint::RenderCache,
}
#[derive(Clone, Copy, Hash, Debug)]
enum GraphTarget {
    Pin {
        binding: usize,
        pin: usize,
        key: usize,
    },
    Drawing {
        layer: usize,
        tween: usize,
    },
    Camera(usize),
    Bone {
        bone: usize,
        key: usize,
    },
    Light {
        layer: usize,
        frame: usize,
    },
    Effects {
        layer: usize,
        band: usize,
        key: usize,
    },
}

impl Editor {
    pub(crate) fn animation_graph_ui(&mut self, ctx: &eframe::egui::Context, canvas: egui::Rect) {
        use crate::{
            design::{Icon, button},
            i18n::tr,
        };
        use eframe::egui;

        if self.hub.home || !self.animation.graph_open {
            return;
        }
        let rig_clock = self.group_rig_frame();
        let drawing_layer = self
            .canvas
            .selected
            .first()
            .map_or(self.layer, |&(layer, _)| layer);
        let layer = &self.doc.layers[drawing_layer];
        let drawing = (!layer.options.locked)
            .then(|| {
                layer
                    .options
                    .tweens
                    .iter()
                    .position(|tween| (tween.start..=tween.end).contains(&self.frame))
            })
            .flatten()
            .map(|tween| {
                let span = &layer.options.tweens[tween];
                (
                    GraphTarget::Drawing {
                        layer: drawing_layer,
                        tween,
                    },
                    &span.curve,
                    span.end - span.start + 1,
                    layer.name.as_str(),
                )
            });
        let cameras = &self.doc.extras.cameras;
        let camera = self
            .feature
            .selected_camera
            .or_else(|| crate::depth::camera(&self.doc, self.frame).map(|camera| camera.id))
            .and_then(|id| cameras.iter().position(|camera| camera.id == id))
            .map(|index| {
                let camera = &cameras[index];
                (
                    GraphTarget::Camera(index),
                    &camera.animation.curve,
                    camera.duration,
                    camera.name.as_str(),
                )
            });
        let bones = &self.doc.extras.rig.bones;
        let bone = self
            .rigging
            .bone
            .and_then(|id| bones.iter().position(|bone| bone.id == id))
            .and_then(|index| {
                let bone = &bones[index];
                let frame = self.group_rig_frame();
                let key = bone.keys.iter().rposition(|key| key.frame <= frame)?;
                let start = &bone.keys[key];
                let duration = bone
                    .keys
                    .get(key + 1)
                    .map_or(1, |end| end.frame - start.frame + 1);
                Some((
                    GraphTarget::Bone { bone: index, key },
                    &start.curve,
                    duration,
                    bone.name.as_str(),
                ))
            });
        let linear = Curve::default();
        let active_layer = &self.doc.layers[self.layer];
        let unlocked = !active_layer.options.locked;
        let light = active_layer
            .options
            .light
            .as_ref()
            .filter(|_| unlocked)
            .and_then(|light| light.timing_segment(self.frame))
            .map(|(start, end, curve)| {
                (
                    GraphTarget::Light {
                        layer: self.layer,
                        frame: start,
                    },
                    curve.unwrap_or(&linear),
                    end - start + 1,
                    active_layer.name.as_str(),
                )
            });
        let effects = unlocked
            .then(|| crate::post::timing_segment(active_layer, self.frame))
            .flatten()
            .map(|(band, key, frames, curve)| {
                (
                    GraphTarget::Effects {
                        layer: self.layer,
                        band,
                        key,
                    },
                    curve.unwrap_or(&linear),
                    frames,
                    active_layer.name.as_str(),
                )
            });
        let pin = self
            .rigging
            .target
            .zip(self.rigging.pin)
            .and_then(|(target, id)| {
                let binding = self
                    .doc
                    .extras
                    .rig
                    .bindings
                    .iter()
                    .position(|b| b.target == target)?;
                let pins = &self.doc.extras.rig.bindings[binding].pins;
                let pin = pins.iter().position(|p| p.id == id)?;
                let key = pins[pin].keys.iter().rposition(|k| k.frame <= rig_clock)?;
                let first = &pins[pin].keys[key];
                let frames = pins[pin]
                    .keys
                    .get(key + 1)
                    .map_or(1, |last| last.frame - first.frame + 1);
                Some((
                    GraphTarget::Pin { binding, pin, key },
                    &first.curve,
                    frames,
                    pins[pin].name.as_str(),
                ))
            });
        let targets = [drawing, camera, bone, light, effects, pin];
        let mut open = true;
        let mut edit = None;
        if !ctx.input(|input| input.pointer.primary_down()) {
            self.animation.graph_transaction = false;
        }
        let mut object_values = false;
        egui::Window::new(tr("Property Curves"))
            .id(egui::Id::unique("animation-graph"))
            .open(&mut open)
            .default_width(560.)
            .default_height(500.)
            .default_pos(canvas.left_top() + Vec2::splat(12.))
            .constrain_to(ctx.content_rect().shrink(8.))
            .max_width((ctx.content_rect().width() - 24.).max(120.))
            .max_height((ctx.content_rect().height() - 40.).max(160.))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui|{
                    ui.selectable_value(&mut self.animation.graph_values,false,tr("Timing"));
                    if ui.selectable_value(&mut self.animation.graph_values,true,tr("Values")).clicked() && self.animation.graph_selected==0 {object_values=true;}
                });
                ui.small(tr(if self.animation.graph_values {"Values set actual properties. Timing changes how a tween progresses."} else {"Timing controls tween progress, from 0% to 100%. It does not change endpoint values."}));
                ui.horizontal_wrapped(|ui| {
                    for (index, (icon, name)) in [
                        (Icon::Tween, "Motion tween"),
                        (Icon::Camera, "Cámara"),
                        (Icon::Bones, "Bone"),
                        (Icon::Bulb, "Light"),
                        (Icon::Fx, "Adjustment layer"),
                        (Icon::Pin, "Puppet pin"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if button(
                            ui,
                            icon,
                            if index == self.animation.graph_selected { name } else { "" },
                            name,
                            index == self.animation.graph_selected,
                            true,
                        )
                        .clicked()
                        {
                            self.animation.graph_selected = index;
                            self.animation.graph_channel = None;
                            self.animation.graph_handle = None;
                            self.animation.graph_transaction = false;
                        }
                    }
                });
                if let Some((target, old, frames, name)) = targets[self.animation.graph_selected] {
                    ui.label(name);
                    let mut curve = old.clone();
                    let phase = match target {
                        GraphTarget::Drawing { layer, .. } => segment(&self.doc.layers[layer], self.frame).map(|(a, b, _)| (self.frame - a) as f32 / (b - a).max(1) as f32),
                        GraphTarget::Camera(index) => {
                            let camera = &self.doc.extras.cameras[index];
                            let local = self.frame.saturating_sub(camera.start).min(camera.duration - 1);
                            let a = camera.animation.keys.iter().rev().find(|key| key.frame <= local).map_or(0, |key| key.frame);
                            camera.animation.keys.iter().find(|key| key.frame > local).map(|b| (local - a) as f32 / (b.frame - a).max(1) as f32)
                        }
                        GraphTarget::Bone { bone, key } => Some(rig_clock.saturating_sub(self.doc.extras.rig.bones[bone].keys[key].frame) as f32 / frames.saturating_sub(1).max(1) as f32),
                        GraphTarget::Light { frame, .. } => Some(self.frame.saturating_sub(frame) as f32 / frames.saturating_sub(1).max(1) as f32),
                        GraphTarget::Pin { binding, pin, key } => Some(rig_clock.saturating_sub(self.doc.extras.rig.bindings[binding].pins[pin].keys[key].frame) as f32 / frames.saturating_sub(1).max(1) as f32),
                        GraphTarget::Effects {layer,band,key} => Some(crate::post::graph_phase(&self.doc.layers[layer],band,key,self.frame,frames)),
                    };
                    let (names,first,last):(Vec<String>,Vec<f32>,Vec<f32>)=match target {
                        GraphTarget::Bone{bone,key}=>{let keys=&self.doc.extras.rig.bones[bone].keys;let a=&keys[key];let b=keys.get(key+1).unwrap_or(a);let v=|k:&crate::rig::BoneKey|vec![k.translation[0],k.translation[1],k.angle.to_degrees(),k.scale,k.stretch];(["Position X","Position Y","Rotation °","Scale","Stretch"].map(str::to_owned).to_vec(),v(a),v(b))},
                        GraphTarget::Pin{binding,pin,key}=>{let keys=&self.doc.extras.rig.bindings[binding].pins[pin].keys;let a=&keys[key];let b=keys.get(key+1).unwrap_or(a);(vec!["Position X".into(),"Position Y".into()],a.position.to_vec(),b.position.to_vec())},
                        GraphTarget::Camera(i)=>{let c=&self.doc.extras.cameras[i];let a=CameraKey{optics:Some(c.optics.clone()),frame:0,center:c.center,zoom:c.zoom,angle:c.angle};let a=&a;let b=c.animation.keys.last().unwrap_or(a);let v=|k:&CameraKey|vec![k.center[0],k.center[1],k.angle.to_degrees(),k.zoom];(["Position X","Position Y","Rotation °","Zoom"].map(str::to_owned).to_vec(),v(a),v(b))},
                        GraphTarget::Light{layer,frame}=>{let l=self.doc.layers[layer].options.light.as_ref().unwrap();let (_,end,_)=l.timing_segment(self.frame).unwrap_or((frame,frame+1,None));(["Position X","Position Y","Radius","Intensity","Angle °","Elevation °","Falloff","Relief","Shadow","Cone °","Softness"].map(str::to_owned).to_vec(),l.property_values(frame),l.property_values(end))},
                        GraphTarget::Effects{layer,band,key}=>crate::post::graph_properties(&self.doc.layers[layer],band,key),
                        _=>Default::default()
                    };
                    let value_phase=if let GraphTarget::Camera(i)=target {self.frame.saturating_sub(self.doc.extras.cameras[i].start) as f32/frames.saturating_sub(1).max(1) as f32}else{phase.unwrap_or(0.)};
                    if self.animation.graph_values {
                        if matches!(target,GraphTarget::Drawing{..}) {
                            if button(ui,Icon::Object,"Object values","Select artwork to edit absolute properties",false,true).clicked(){object_values=true;}
                        }else {ui.push_id(target,|ui|{ui.add_enabled_ui(!self.playing,|ui|{crate::property_channels::segment_editor(ui,&mut curve,&names,&first,&last,frames,value_phase);});});}
                    } else {
                    ui.add_enabled_ui(!self.playing, |ui| {
                    let labels: &[&str] = match target {
                        GraphTarget::Drawing { layer, tween } if !self.doc.layers[layer].options.tweens[tween].shape => &["Position X", "Position Y", "Rotation", "Scale X", "Scale Y"],
                        GraphTarget::Camera(_) => &["Position X", "Position Y", "Rotation", "Zoom"],
                        GraphTarget::Bone { .. } => &["Position X", "Position Y", "Rotation", "Scale", "Stretch"],
                        GraphTarget::Pin { .. } => &["Position X", "Position Y"],
                        _ => &[],
                    };
                    if !labels.is_empty() {
                        let previous = self.animation.graph_channel;
                        egui::ComboBox::from_id_salt("graph-property-channel")
                            .selected_text(self.animation.graph_channel.and_then(|i| labels.get(i)).map_or(tr("Shared timing"), |label| tr(label)))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.animation.graph_channel, None, tr("Shared timing"));
                                for (index, label) in labels.iter().enumerate() {
                                    ui.selectable_value(&mut self.animation.graph_channel, Some(index), tr(label));
                                }
                            });
                        if previous != self.animation.graph_channel {
                            self.animation.graph_handle = None;
                            self.animation.graph_transaction = false;
                        }
                    } else {
                        self.animation.graph_channel = None;
                    }
                    if let Some(channel) = self.animation.graph_channel {
                        let mut custom = curve.channels[channel].is_some();
                        if ui.checkbox(&mut custom, tr("Independent channel curve")).changed() {
                            curve.channels[channel] = custom.then(|| ChannelCurve::from_curve(&curve));
                        }
                        let mut scalar = curve.channels[channel].as_ref().map_or_else(|| {
                            let mut shared = curve.clone();
                            shared.channels = Default::default();
                            shared
                        }, ChannelCurve::curve);
                        ui.add_enabled_ui(custom, |ui| {
                            crate::visual_controls::timing_controls_at(ui, &mut scalar, &mut self.animation.graph_handle, frames, phase);
                        });
                        if custom {
                            curve.channels[channel] = Some(ChannelCurve::from_curve(&scalar));
                        }
                        ui.small(tr("Other channels keep their timing. Disable the override to follow Shared timing again."));
                    } else {
                        let channels = curve.channels.clone();
                        crate::visual_controls::timing_controls_at(ui, &mut curve, &mut self.animation.graph_handle, frames, phase);
                        curve.channels = channels;
                    }

                    });
                    }
                    if self.playing {ui.label(tr("Pause playback to edit keys."));}
                    if curve != *old && curve.valid() {
                        edit = Some((target, curve));
                    }
                } else {
                    ui.label(tr(match self.animation.graph_selected {
                        0=>"Select a tween on an unlocked artwork layer. Use Values for individual objects.",
                        1=>"Select an animated camera segment.",2=>"Select a bone with pose keys.",3=>"Select a light layer with animation keys.",4=>"Select an adjustment layer with effect keys.",_=>"Select a Puppet pin with animation keys.",
                    }));
                    if self.animation.graph_selected==0 && button(ui,Icon::Object,"Object values","Select artwork to edit absolute properties",false,true).clicked(){object_values=true;}
                }
            });
        if object_values {
            open = false;
            self.property_curves_requested = true;
        }
        self.animation.graph_open = open;
        if let Some((target, curve)) = edit {
            if !self.animation.graph_transaction {
                let selected = self.canvas.selected.clone();
                self.checkpoint();
                self.canvas.selected = selected;
            }
            self.animation.graph_transaction =
                ctx.input(|i| i.pointer.primary_down()) || ctx.egui_wants_keyboard_input();
            match target {
                GraphTarget::Pin { binding, pin, key } => {
                    self.doc.extras.rig.bindings[binding].pins[pin].keys[key].curve = curve;
                }
                GraphTarget::Drawing { layer, tween } => {
                    self.doc.layers[layer].options.tweens[tween].curve = curve
                }
                GraphTarget::Camera(camera) => {
                    self.doc.extras.cameras[camera].animation.curve = curve
                }
                GraphTarget::Bone { bone, key } => {
                    self.doc.extras.rig.bones[bone].keys[key].curve = curve
                }
                GraphTarget::Light { layer, frame } => {
                    if let Some(light) = &mut self.doc.layers[layer].options.light {
                        light.set_timing(frame, curve);
                    }
                }
                GraphTarget::Effects { layer, band, key } => {
                    crate::post::set_timing(&mut self.doc.layers[layer], band, key, curve);
                }
            }
            self.recover();
        }
    }
}

pub fn scene_from(doc: &Document, id: u64, name: String) -> Scene {
    Scene {
        markers: doc.extras.markers.clone(),
        tags: doc.extras.tags.clone(),
        rig: doc.extras.rig.clone(),
        media_tracks: doc.extras.media.tracks.clone(),
        id,
        name,
        layers: doc.layers.clone(),
        folders: doc.extras.folders.clone(),
        cameras: doc.extras.cameras.clone(),
        perspective: doc.extras.perspective.clone(),
    }
}
pub fn store_scene(doc: &mut Document) {
    if !doc.extras.scenes.is_empty() {
        let index = doc.extras.active_scene.min(doc.extras.scenes.len() - 1);
        let old = &doc.extras.scenes[index];
        let scene = scene_from(doc, old.id, old.name.clone());
        doc.extras.scenes[index] = scene;
    }
}
pub fn scene_doc(doc: &Document, index: usize) -> Document {
    let mut result = doc.clone();
    if !doc.extras.scenes.is_empty() && index != doc.extras.active_scene {
        let s = &doc.extras.scenes[index];
        result.layers = s.layers.clone();
        result.extras.markers = s.markers.clone();
        result.extras.tags = s.tags.clone();
        result.extras.rig = s.rig.clone();
        result.extras.media.tracks = s.media_tracks.clone();
        result.extras.folders = s.folders.clone();
        result.extras.cameras = s.cameras.clone();
        result.extras.perspective = s.perspective.clone();
    }
    result.extras.scenes = Default::default();
    result.extras.active_scene = 0;
    result
}
pub fn movie_count(doc: &Document) -> usize {
    if doc.extras.scenes.is_empty() {
        return doc.layers[0].frames.len();
    }
    doc.extras
        .scenes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if i == doc.extras.active_scene {
                doc.layers[0].frames.len()
            } else {
                s.layers[0].frames.len()
            }
        })
        .sum()
}
pub fn locate(doc: &Document, mut frame: usize) -> (usize, usize) {
    if doc.extras.scenes.is_empty() {
        return (0, frame.min(doc.layers[0].frames.len() - 1));
    }
    for (i, s) in doc.extras.scenes.iter().enumerate() {
        let count = if i == doc.extras.active_scene {
            doc.layers[0].frames.len()
        } else {
            s.layers[0].frames.len()
        };
        if frame < count {
            return (i, frame);
        }
        frame -= count;
    }
    let i = doc.extras.scenes.len() - 1;
    (i, scene_doc(doc, i).layers[0].frames.len() - 1)
}
pub fn movie_offset(doc: &Document, local: usize) -> usize {
    doc.extras
        .scenes
        .iter()
        .take(doc.extras.active_scene)
        .map(|s| s.layers[0].frames.len())
        .sum::<usize>()
        + local
}
pub fn resolve_movie(doc: &Document, f: usize, camera: bool) -> Vec<(usize, usize, Mark)> {
    let (i, f) = locate(doc, f);
    crate::features::resolve_export(&scene_doc(doc, i), f, camera)
}
pub fn movie_svg(doc: &Document, f: usize) -> String {
    let (i, f) = locate(doc, f);
    scene_doc(doc, i).svg(f)
}
fn control(mark: &Mark) -> Vec<Pos2> {
    if mark.rectangle {
        return crate::vector::flatten(mark, 0.1);
    }
    if !mark.nodes.is_empty() {
        mark.nodes
            .iter()
            .take(86)
            .flat_map(|n| [n.position, n.in_handle, n.out_handle])
            .map(crate::vector::pos)
            .collect()
    } else {
        mark.points
            .iter()
            .take(256)
            .copied()
            .map(crate::vector::pos)
            .collect()
    }
}
pub fn delta(a: &Mark, b: &Mark) -> [f32; 4] {
    let p = control(a);
    let q = control(b);
    if p.len() != q.len() || p.len() < 2 {
        let a = crate::vector::control_bounds(a).size();
        let b = crate::vector::control_bounds(b).size();
        return [b.x / a.x.max(0.001), 0., 0., b.y / a.y.max(0.001)];
    }
    let origin = p[0];
    let i = (1..p.len())
        .max_by(|&i, &j| {
            p[i].distance_sq(origin)
                .total_cmp(&p[j].distance_sq(origin))
        })
        .unwrap();
    let u = p[i] - origin;
    let v = q[i] - q[0];
    let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
    let j = (0..p.len())
        .max_by(|&i, &j| {
            cross(u, p[i] - origin)
                .abs()
                .total_cmp(&cross(u, p[j] - origin).abs())
        })
        .unwrap();
    let w = p[j] - origin;
    let z = q[j] - q[0];
    let det = cross(u, w);
    if det.abs() > 0.001 {
        [
            (v.x * w.y - z.x * u.y) / det,
            (v.y * w.y - z.y * u.y) / det,
            (z.x * u.x - v.x * w.x) / det,
            (z.y * u.x - v.y * w.x) / det,
        ]
    } else {
        let len = u.length_sq().max(0.001);
        let x = u.dot(v) / len;
        let y = cross(u, v) / len;
        [x, y, -y, x]
    }
}
pub fn shortest(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
pub fn interpolate(a: &Mark, b: &Mark, t: f32, curve: &Curve) -> Mark {
    let raw_t = t;
    let t = curve.time(t);
    let center = crate::vector::control_bounds(a).center();
    let target = crate::vector::control_bounds(b).center();
    let position = curve.channel_point_at(center, target, raw_t, t);
    let m = delta(a, b);
    let sx = Vec2::new(m[0], m[1]).length().max(0.00001);
    let sy = (m[0] * m[3] - m[1] * m[2]) / sx;
    let angle = curve
        .value(
            2,
            raw_t,
            (shortest(m[1].atan2(m[0])) * curve.channel_time_or(2, raw_t, t)).to_degrees(),
        )
        .to_radians();
    let scale = Vec2::new(
        curve.value(
            3,
            raw_t,
            (1. + (sx - 1.) * curve.channel_time_or(3, raw_t, t)) * 100.,
        ) / 100.,
        curve.value(
            4,
            raw_t,
            (1. + (sy - 1.) * curve.channel_time_or(4, raw_t, t)) * 100.,
        ) / 100.,
    );
    let mut out = crate::vector::transform(a, |p| {
        position + crate::canvas::rotate((p - center) * scale, angle)
    });
    if let (Some(first), Some(last)) = (out.style.instance.as_mut(), b.style.instance.as_ref()) {
        first.first = (first.first as f32 * (1. - t) + last.first as f32 * t).round() as usize;
    }
    out.style.appearance = a.style.appearance.mix(b.style.appearance, t);
    let identity = [1., 1., 1., 1., 0., 0., 0., 0.];
    if a.style.instance_color.is_some() || b.style.instance_color.is_some() {
        let first = a.style.instance_color.unwrap_or(identity);
        let last = b.style.instance_color.unwrap_or(identity);
        out.style.instance_color = Some(std::array::from_fn(|i| first[i] * (1. - t) + last[i] * t));
    }
    out
}
pub fn span(layer: &Layer, frame: usize) -> Option<&Tween> {
    layer
        .options
        .tweens
        .iter()
        .find(|s| frame >= s.start && frame <= s.end)
}
pub fn segment(layer: &Layer, frame: usize) -> Option<(usize, usize, &Tween)> {
    let span = span(layer, frame)?;
    let a = (span.start..=frame)
        .rev()
        .find(|&f| layer.key(f))
        .unwrap_or(span.start);
    let b = (frame + 1..=span.end)
        .find(|&f| layer.key(f))
        .unwrap_or(span.end);
    (a < b).then_some((a, b, span))
}
pub fn marks(layer: &Layer, frame: usize) -> SharedVec<Mark> {
    crate::property_channels::evaluate(layer, frame, base_marks(layer, frame))
}
fn base_marks(layer: &Layer, frame: usize) -> SharedVec<Mark> {
    if layer.frames.is_empty() {
        return Default::default();
    }
    let frame = frame.min(layer.frames.len() - 1);
    if layer.key(frame) {
        return layer.frames[frame].clone();
    }
    let Some((a, b, span)) = segment(layer, frame) else {
        return layer.frames[frame].clone();
    };
    let t = (frame - a) as f32 / (b - a) as f32;
    if span.shape {
        let first = &layer.frames[a];
        let last = &layer.frames[b];
        if !shape_pair(first, last) {
            return first.clone();
        }
        let t = span.curve.time(t);
        return first
            .iter()
            .zip(last.iter())
            .map(|(a, b)| morph(a, b, t))
            .collect();
    }
    let targets: std::collections::HashMap<_, _> = layer.frames[b]
        .iter()
        .filter(|m| m.style.track != 0)
        .map(|m| (m.style.track, m))
        .collect();
    layer.frames[a]
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let target = targets
                .get(&m.style.track)
                .copied()
                .or_else(|| layer.frames[b].get(i));
            target.map_or_else(|| m.clone(), |n| interpolate(m, n, t, &span.curve))
        })
        .collect()
}

pub(crate) fn shape_pair(first: &[Mark], last: &[Mark]) -> bool {
    shape_pair_with(first, last, |a, b| a == 0 || b == 0 || a == b)
}

pub(crate) fn shape_pair_with(
    first: &[Mark],
    last: &[Mark],
    match_tracks: impl Fn(u64, u64) -> bool,
) -> bool {
    !first.is_empty()
        && first.len() == last.len()
        && first.iter().zip(last).all(|(a, b)| {
            [a, b].iter().all(|m| {
                m.style.instance.is_none()
                    && m.style.text.is_none()
                    && m.style.media_image.is_none()
                    && !m.style.raster_tile
                    && !m.style.guide
                    && (!m.nodes.is_empty() || !m.points.is_empty())
            }) && match_tracks(a.style.track, b.style.track)
                && a.closed == b.closed
                && a.rectangle == b.rectangle
                && a.stroke == b.stroke
                && a.nodes.len() == b.nodes.len()
                && a.points.len() == b.points.len()
                && a.holes.len() == b.holes.len()
                && a.holes
                    .iter()
                    .zip(b.holes.iter())
                    .all(|(a, b)| a.len() == b.len())
                && a.width_profile.len() == b.width_profile.len()
                && a.fill.is_some() == b.fill.is_some()
                && match (&a.style.gradient, &b.style.gradient) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.radial == b.radial && a.stops.len() == b.stops.len(),
                    _ => false,
                }
                && match (&a.style.stroke_gradient, &b.style.stroke_gradient) {
                    (None, None) => true,
                    (Some(a), Some(b)) => a.radial == b.radial && a.stops.len() == b.stops.len(),
                    _ => false,
                }
        })
}

pub(crate) fn shape_diagnostics(
    first: &[Mark],
    last: &[Mark],
) -> Vec<(Option<usize>, Vec<&'static str>)> {
    let mut rows = Vec::new();
    if first.is_empty() || last.is_empty() {
        rows.push((None, vec!["Both keyframes need vector artwork."]));
    }
    if first.len() != last.len() {
        rows.push((None, vec!["The keyframes have different object counts."]));
    }
    for (index, (a, b)) in first.iter().zip(last).enumerate().take(200) {
        if shape_pair(std::slice::from_ref(a), std::slice::from_ref(b)) {
            continue;
        }
        let mut reasons = Vec::new();
        if [a, b].iter().any(|m| {
            m.style.instance.is_some()
                || m.style.media_image.is_some()
                || m.style.text.is_some()
                || m.style.raster_tile
                || m.style.guide
        }) {
            reasons.push("Convert symbols, text or images to editable vector artwork first.");
        }
        if a.style.track != 0 && b.style.track != 0 && a.style.track != b.style.track {
            reasons.push("These objects belong to different tracks; match their object order.");
        }
        if a.nodes.len() != b.nodes.len() || a.points.len() != b.points.len() {
            reasons.push("The paths have different node or point counts.");
        }
        if a.closed != b.closed || a.rectangle != b.rectangle {
            reasons.push("One path is open or uses a different primitive type.");
        }
        if a.stroke != b.stroke || a.fill.is_some() != b.fill.is_some() {
            reasons.push("Fill and stroke channels do not match.");
        }
        if a.holes.len() != b.holes.len()
            || a.holes
                .iter()
                .zip(b.holes.iter())
                .any(|(a, b)| a.len() != b.len())
        {
            reasons.push("The holes have different boundaries or point counts.");
        }
        if a.width_profile.len() != b.width_profile.len() {
            reasons.push("The variable-width profiles have different stop counts.");
        }
        for (ga, gb) in [
            (a.style.gradient.as_ref(), b.style.gradient.as_ref()),
            (
                a.style.stroke_gradient.as_ref(),
                b.style.stroke_gradient.as_ref(),
            ),
        ] {
            if !match (ga, gb) {
                (None, None) => true,
                (Some(a), Some(b)) => a.radial == b.radial && a.stops.len() == b.stops.len(),
                _ => false,
            } {
                reasons.push("Gradient types or stop counts do not match.");
                break;
            }
        }
        if reasons.is_empty() {
            reasons.push("This path has no editable geometry.");
        }
        rows.push((Some(index), reasons));
    }
    rows
}
impl Editor {
    pub(crate) fn shape_diagnostic_ui(&mut self, ctx: &egui::Context) {
        let Some((layer, start, end)) = self.animation.shape_diagnostic else {
            return;
        };
        let Some(drawing) = self.doc.layers.get(layer).filter(|l| end < l.frames.len()) else {
            self.animation.shape_diagnostic = None;
            return;
        };
        let rows = shape_diagnostics(&drawing.frames[start], &drawing.frames[end]);
        let mut open = true;
        let mut select = None;
        egui::Window::new(crate::i18n::tr("Shape Tween diagnostics")).open(&mut open).default_width(480.).show(ctx, |ui| {
            ui.label(format!("{} · {} → {}", drawing.name, start+1, end+1));
            ui.label(crate::i18n::tr("Duplicate a keyframe before editing nodes to preserve correspondence. Changes are never made automatically."));
            egui::ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                for (index,reasons) in &rows {
                    ui.group(|ui| {
                        if let Some(index) = index {
                            ui.strong(format!("{} {}", crate::i18n::tr("Object"), index+1));
                            ui.horizontal(|ui| {
                                if ui.button(crate::i18n::tr("Select first drawing")).clicked() { select = Some((start,*index)); }
                                if ui.button(crate::i18n::tr("Select last drawing")).clicked() { select = Some((end,*index)); }
                            });
                        }
                        for reason in reasons { ui.label(crate::i18n::tr(reason)); }
                    });
                }
                if rows.is_empty() { ui.label(crate::i18n::tr("The drawings are compatible now. Create the Shape Tween again.")); }
            });
        });
        if let Some((frame, index)) = select {
            self.playing = false;
            self.frame = frame;
            self.layer = layer;
            self.canvas.clear_selection();
            self.canvas.selected = vec![(layer, index)];
        }
        if !open {
            self.animation.shape_diagnostic = None;
        }
    }
}

pub(crate) fn morph(a: &Mark, b: &Mark, t: f32) -> Mark {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    let point = |a: [f32; 2], b: [f32; 2]| std::array::from_fn(|i| mix(a[i], b[i]));
    let color = |a: [u8; 4], b: [u8; 4]| {
        std::array::from_fn(|i| mix(a[i].into(), b[i].into()).round() as u8)
    };
    let points =
        |a: &[[f32; 2]], b: &[[f32; 2]]| a.iter().zip(b).map(|(&a, &b)| point(a, b)).collect();
    let mut out = a.clone();
    out.points = points(&a.points, &b.points);
    out.nodes = a
        .nodes
        .iter()
        .zip(b.nodes.iter())
        .map(|(a, b)| crate::document::Node {
            mode: if a.mode == b.mode {
                a.mode
            } else {
                crate::node_edit::Mode::Inferred
            },
            position: point(a.position, b.position),
            in_handle: point(a.in_handle, b.in_handle),
            out_handle: point(a.out_handle, b.out_handle),
        })
        .collect();
    out.holes = a
        .holes
        .iter()
        .zip(b.holes.iter())
        .map(|(a, b)| points(a, b))
        .collect();
    out.width = mix(a.width, b.width);
    out.width_profile = a
        .width_profile
        .iter()
        .zip(b.width_profile.iter())
        .map(|(a, b)| crate::width::WidthStop {
            t: mix(a.t, b.t),
            width: mix(a.width, b.width),
        })
        .collect();
    out.style.appearance = a.style.appearance.mix(b.style.appearance, t);
    out.color = color(a.color, b.color);
    out.fill = a.fill.zip(b.fill).map(|(a, b)| color(a, b));
    if a.style.palette_fill != b.style.palette_fill {
        out.style.palette_fill = None;
    }
    if a.style.palette_stroke != b.style.palette_stroke {
        out.style.palette_stroke = None;
    }
    if let (Some(gradient), Some(b)) = (&mut out.style.gradient, &b.style.gradient) {
        gradient.start = point(gradient.start, b.start);
        gradient.end = point(gradient.end, b.end);
        for (a, b) in gradient.stops.iter_mut().zip(b.stops.iter()) {
            a.t = mix(a.t, b.t);
            a.color = color(a.color, b.color);
        }
    }
    if let (Some(gradient), Some(b)) = (&mut out.style.stroke_gradient, &b.style.stroke_gradient) {
        gradient.start = point(gradient.start, b.start);
        gradient.end = point(gradient.end, b.end);
        for (a, b) in gradient.stops.iter_mut().zip(b.stops.iter()) {
            a.t = mix(a.t, b.t);
            a.color = color(a.color, b.color);
        }
    }
    out
}

impl Editor {
    pub(crate) fn create_shape_tween(&mut self, layer: usize, frame: usize) {
        self.finish_pending_pen();
        let drawing = &self.doc.layers[layer];
        if drawing.options.raster || !crate::frame_workflow::editable(drawing) {
            return;
        }
        let start = drawing.exposure(frame).start;
        let end = drawing.exposure(frame).end;
        if end >= drawing.frames.len() || end - start < 2 {
            self.status =
                crate::i18n::tr("Shape Tween needs two keyframes with room in between.").into();
            return;
        }
        if !shape_pair(&drawing.frames[start], &drawing.frames[end]) {
            self.animation.shape_diagnostic = Some((layer, start, end));
            self.status = crate::i18n::tr("Duplicate the first drawing and edit its nodes to create a compatible Shape Tween.").into();
            return;
        }
        self.checkpoint();
        let tweens = &mut self.doc.layers[layer].options.tweens;
        let curve = tweens
            .iter()
            .find(|span| span.start == start && span.end == end)
            .map_or_else(Curve::default, |span| span.curve.clone());
        // Keep adjacent segments when converting part of an existing tween.
        let mut spans = Vec::new();
        for span in tweens.iter() {
            if span.end <= start || span.start >= end {
                spans.push(span.clone());
            } else {
                if span.start < start {
                    spans.push(Tween {
                        end: start,
                        ..span.clone()
                    });
                }
                if span.end > end {
                    spans.push(Tween {
                        start: end,
                        ..span.clone()
                    });
                }
            }
        }
        spans.push(Tween {
            start,
            end,
            curve,
            shape: true,
        });
        spans.sort_by_key(|span| span.start);
        *tweens = spans.into();
        self.layer = layer;
        self.frame = frame;
        self.playing = false;
        self.restart_media_audio();
        self.recover();
    }
}
pub fn camera_at(camera: &Camera, frame: usize) -> CameraKey {
    let local = frame.saturating_sub(camera.start).min(camera.duration - 1);
    let absolute_phase = local as f32 / camera.duration.saturating_sub(1).max(1) as f32;
    let base = CameraKey {
        optics: Some(camera.optics.clone()),
        frame: 0,
        center: camera.center,
        zoom: camera.zoom,
        angle: camera.angle,
    };
    let a = camera
        .animation
        .keys
        .iter()
        .rev()
        .find(|k| k.frame <= local)
        .unwrap_or(&base);
    let Some(b) = camera.animation.keys.iter().find(|k| k.frame > local) else {
        let mut key = a.clone();
        key.optics = Some(a.optics(camera));
        let curve = &camera.animation.curve;
        key.center = std::array::from_fn(|i| curve.value(i, absolute_phase, key.center[i]));
        key.angle = curve
            .value(2, absolute_phase, key.angle.to_degrees())
            .to_radians();
        key.zoom = curve.value(3, absolute_phase, key.zoom).clamp(0.01, 100.);
        return key;
    };
    let raw_t = (local - a.frame) as f32 / (b.frame - a.frame) as f32;
    let curve = &camera.animation.curve;
    let t = curve.time(raw_t);
    let zoom_t = curve.channel_time_or(3, raw_t, t);
    CameraKey {
        optics: Some(a.optics(camera).interpolate(&b.optics(camera), t)),
        frame: local,
        center: {
            let p = curve.timed_point(
                crate::vector::pos(a.center),
                crate::vector::pos(b.center),
                raw_t,
                t,
            );
            [
                curve.value(0, absolute_phase, p.x),
                curve.value(1, absolute_phase, p.y),
            ]
        },
        zoom: curve
            .value(3, absolute_phase, a.zoom * (1. - zoom_t) + b.zoom * zoom_t)
            .clamp(0.01, 100.),
        angle: curve
            .value(
                2,
                absolute_phase,
                (a.angle + shortest(b.angle - a.angle) * curve.channel_time_or(2, raw_t, t))
                    .to_degrees(),
            )
            .to_radians(),
    }
}
pub fn camera_record(camera: &mut Camera, key: CameraKey) {
    if key.frame == 0 {
        camera.center = key.center;
        camera.zoom = key.zoom;
        camera.angle = key.angle;
        if let Some(optics) = &key.optics {
            camera.optics = optics.clone();
        }
    }
    if let Some(k) = camera
        .animation
        .keys
        .iter_mut()
        .find(|k| k.frame == key.frame)
    {
        *k = key;
    } else {
        camera.animation.keys.push(key);
        camera.animation.keys.sort_by_key(|k| k.frame);
    }
}
pub fn validate(doc: &Document) -> Result<(), String> {
    for layer in &doc.layers {
        for s in &layer.options.tweens {
            if s.start >= s.end || s.end >= layer.frames.len() || !s.curve.valid() {
                return Err("Invalid motion span".into());
            }
        }
        if layer.options.tweens.len() > 10000 {
            return Err("Too many motion spans".into());
        }
    }
    for c in &doc.extras.cameras {
        if !c.animation.curve.valid()
            || c.animation.keys.len() > 10000
            || c.animation
                .keys
                .windows(2)
                .any(|k| k[0].frame >= k[1].frame)
            || c.animation.keys.iter().any(|k| {
                k.frame >= c.duration
                    || k.optics.as_ref().is_some_and(|o| !o.valid())
                    || !k.zoom.is_finite()
                    || !(0.01..=100.).contains(&k.zoom)
                    || !k.angle.is_finite()
                    || k.center.iter().any(|v| !v.is_finite() || v.abs() > 1e7)
            })
        {
            return Err("Invalid camera animation".into());
        }
    }
    if doc.extras.scenes.len() > 100
        || (!doc.extras.scenes.is_empty() && doc.extras.active_scene >= doc.extras.scenes.len())
    {
        return Err("Invalid scene catalogue".into());
    }
    let mut ids = std::collections::HashSet::new();
    for (i, s) in doc.extras.scenes.iter().enumerate() {
        if !ids.insert(s.id) || s.layers.is_empty() {
            return Err("Invalid scene".into());
        }
        if i != doc.extras.active_scene {
            scene_doc(doc, i).validate()?;
        }
    }
    if !doc.extras.scenes.is_empty() && movie_count(doc) > 100000 {
        return Err("Movie exceeds 100000 frames".into());
    }
    Ok(())
}
impl Editor {
    // Transform gestures may materialize an explicitly enabled tween, but must
    // never create a new tween merely because artwork is moved.
    pub fn autokey_motion(&mut self, ids: &[(usize, usize)]) {
        self.materialize_motion(ids);
    }
    pub fn materialize_motion(&mut self, ids: &[(usize, usize)]) {
        let mut layers: Vec<_> = ids.iter().map(|i| i.0).collect();
        layers.sort_unstable();
        layers.dedup();
        for l in layers {
            if span(&self.doc.layers[l], self.frame).is_some()
                && !self.doc.layers[l].key(self.frame)
            {
                let marks = marks(&self.doc.layers[l], self.frame);
                let layer = &mut self.doc.layers[l];
                layer.init_keys();
                layer.frames[self.frame] = marks;
                layer.options.keys[self.frame] = true;
            }
        }
    }
    pub fn create_motion(&mut self) {
        let l = self.layer;
        if self.doc.layers[l].options.raster || self.adjustment_active() {
            return;
        }
        if self.doc.layers[l].options.animation_track {
            return;
        }
        if self.doc.layers[l].options.locked
            || self.doc.layers[l].options.mannequin.is_some()
            || self.doc.layers[l].frames[self.frame].is_empty()
        {
            return;
        }
        let ids = self.canvas.selected.clone();
        self.checkpoint();
        let start = self.frame;
        let count = self.doc.layers[l].frames.len();
        let end = (start + 1..count)
            .find(|&f| self.doc.layers[l].key(f) && !self.doc.layers[l].frames[f].is_empty())
            .unwrap_or((start + 9).min(count - 1));
        if end <= start {
            self.canvas.selected = ids;
            return;
        }
        let layer = &mut self.doc.layers[l];
        layer.init_keys();
        layer.options.keys[start] = true;
        let mut source = layer.frames[start].clone();
        for m in &mut source {
            if m.style.track == 0 {
                m.style.track = crate::features::id();
            }
        }
        layer.frames[start] = source.clone();
        if layer.frames[end].is_empty() {
            layer.frames[end] = source.clone();
        } else {
            for (i, m) in layer.frames[end].iter_mut().enumerate() {
                if m.style.track == 0 {
                    m.style.track = source
                        .get(i)
                        .map_or_else(crate::features::id, |m| m.style.track);
                }
            }
        }
        layer.options.keys[end] = true;
        for f in start + 1..end {
            if layer.frames[f].is_empty() || !layer.key(f) {
                layer.options.keys[f] = false;
                layer.frames[f] = source.clone();
            }
        }
        layer
            .options
            .tweens
            .retain(|s| s.end <= start || s.start >= end);
        layer.options.tweens.push(Tween {
            start,
            end,
            curve: Default::default(),
            shape: false,
        });
        layer.options.tweens.sort_by_key(|s| s.start);
        self.canvas.selected = ids;
        self.recover();
    }
    pub fn advance_animation(&mut self, steps: usize) {
        self.animation.clock = self.animation.clock.saturating_add(steps);
        if let Some((start, end)) = self.loop_range() {
            let offset = self.frame.clamp(start, end) - start;
            let length = end - start + 1;
            self.frame = start + (offset + steps) % length;
            if offset + steps >= length {
                self.animation.clock = self.frame;
                self.restart_media_audio();
            }
        } else if self.animation.play_all && !self.doc.extras.scenes.is_empty() {
            let global = (movie_offset(&self.doc, self.frame) + steps) % movie_count(&self.doc);
            let (index, local) = locate(&self.doc, global);
            if index != self.doc.extras.active_scene {
                self.switch_scene(index);
            }
            self.frame = local;
        } else {
            self.frame = (self.frame + steps) % self.doc.layers[0].frames.len();
        }
    }
}

impl State {
    pub(crate) fn select_property_target(&mut self, target: usize) {
        self.graph_selected = target;
        self.graph_channel = None;
        self.graph_handle = None;
    }
}

#[cfg(test)]
mod independent_channel_tests {
    use super::*;
    fn delayed() -> ChannelCurve {
        ChannelCurve {
            pace: [1. / 3.; 2],
            ease: Curve::default().ease,
            timing: Some(vec![[0.5, 0.2]]),
        }
    }
    fn drawings() -> (Mark, Mark) {
        let a = Mark {
            points: vec![[10., 10.], [50., 30.]].into(),
            rectangle: true,
            closed: true,
            fill: Some([200, 40, 80, 255]),
            ..Default::default()
        };
        let center = crate::vector::control_bounds(&a).center();
        let b = crate::vector::transform(&a, |p| {
            center + (p - center) * Vec2::new(2., 3.) + Vec2::new(100., 200.)
        });
        (a, b)
    }
    #[test]
    fn independent_x_does_not_change_y_or_scale_and_native_roundtrips() {
        let (a, b) = drawings();
        let mut curve = Curve::default();
        let baseline = crate::vector::control_bounds(&interpolate(&a, &b, 0.5, &curve));
        curve.channels[0] = Some(delayed());
        assert!(curve.valid());
        let changed = crate::vector::control_bounds(&interpolate(&a, &b, 0.5, &curve));
        assert!((changed.center().x - 50.).abs() < 0.01);
        assert!((changed.center().y - baseline.center().y).abs() < 0.01);
        assert!((changed.width() - baseline.width()).abs() < 0.01);
        assert!((changed.height() - baseline.height()).abs() < 0.01);
        let mut doc = crate::fresh_document();
        let count = doc.layers[0].frames.len();
        doc.layers[0].options.keys = vec![false; count].into();
        doc.layers[0].options.keys[0] = true;
        doc.layers[0].options.keys[10] = true;
        doc.layers[0].frames[0] = vec![a].into();
        doc.layers[0].frames[10] = vec![b].into();
        doc.layers[0].options.tweens = vec![Tween {
            start: 0,
            end: 10,
            shape: false,
            curve,
        }]
        .into();
        let restored =
            crate::native_project::decode_if_native(&crate::native_project::encode(&doc).unwrap())
                .unwrap()
                .unwrap();
        assert!(
            doc.layers[0].options.tweens[0].curve == restored.layers[0].options.tweens[0].curve
        );
        assert!(marks(&doc.layers[0], 5) == marks(&restored.layers[0], 5));
    }
    #[test]
    fn legacy_curves_keep_identical_evaluation_and_invalid_channel_is_rejected() {
        let legacy: Curve = serde_json::from_str(
            r#"{"pace":[0.2,0.6],"ease":[[0.1,0.3],[0.8,0.9]],"path":[[4,8],[20,-10]]}"#,
        )
        .unwrap();
        for i in 0..=100 {
            let t = i as f32 / 100.;
            for channel in 0..5 {
                assert_eq!(legacy.channel_time(channel, t), legacy.time(t));
            }
            assert_eq!(
                legacy.channel_point(Pos2::ZERO, Pos2::new(100., 200.), t),
                legacy.point(Pos2::ZERO, Pos2::new(100., 200.), legacy.time(t))
            );
        }
        let mut bad = legacy;
        bad.channels[2] = Some(delayed());
        bad.channels[2].as_mut().unwrap().timing.as_mut().unwrap()[0][0] = f32::NAN;
        assert!(!bad.valid());
    }
    #[test]
    #[ignore = "headless graph UI visual QA; use isolated LOCALAPPDATA"]
    fn independent_channel_graph_visual_qa() {
        assert!(
            std::path::Path::new(&std::env::var("LOCALAPPDATA").unwrap())
                .ends_with("manual-sandbox")
        );
        let mut doc = crate::fresh_document();
        doc.width = 1280;
        doc.height = 720;
        doc.layers.truncate(1);
        let a = Mark {
            points: vec![[800., 200.], [1000., 450.]].into(),
            rectangle: true,
            closed: true,
            fill: Some([120, 80, 220, 255]),
            ..Default::default()
        };
        let b = crate::vector::transform(&a, |p| p + Vec2::new(100., 100.));
        let count = doc.layers[0].frames.len();
        doc.layers[0].frames.fill(vec![a.clone()].into());
        doc.layers[0].frames[10] = vec![b].into();
        doc.layers[0].options.keys = vec![false; count].into();
        doc.layers[0].options.keys[0] = true;
        doc.layers[0].options.keys[10] = true;
        let mut curve = Curve::default();
        curve.channels[0] = Some(delayed());
        doc.layers[0].options.tweens = vec![Tween {
            start: 0,
            end: 10,
            shape: false,
            curve,
        }]
        .into();
        crate::manual_visuals::screenshot_setup(
            doc,
            5,
            crate::canvas::Tool::Select,
            false,
            std::path::Path::new("target/qa/channel-graph.png"),
            |_, editor| {
                editor.canvas.selected = vec![(0, 0)];
                editor.animation.graph_open = true;
                editor.animation.graph_channel = Some(0);
            },
        );
    }

    #[test]
    fn camera_channels_do_not_change_other_properties() {
        let mut camera = Camera {
            id: 1,
            name: "Camera".into(),
            start: 0,
            duration: 11,
            center: [0., 0.],
            zoom: 1.,
            angle: 0.,
            optics: Default::default(),
            animation: Default::default(),
        };
        camera.animation.keys = vec![CameraKey {
            frame: 10,
            center: [100., 200.],
            zoom: 3.,
            angle: 1.,
            optics: None,
        }]
        .into();
        let baseline = camera_at(&camera, 5);
        camera.animation.curve.channels[0] = Some(delayed());
        let result = camera_at(&camera, 5);
        assert!((result.center[0] - 20.).abs() < 0.01);
        assert_eq!(result.center[1], baseline.center[1]);
        assert_eq!(result.angle, baseline.angle);
        assert_eq!(result.zoom, baseline.zoom);
    }
}

#[cfg(test)]
mod camera_value_regressions {
    use super::*;
    #[test]
    fn camera_values_use_one_clock_across_multiple_pose_segments() {
        let mut camera:Camera=serde_json::from_value(serde_json::json!({"id":1,"name":"Camera","start":0,"duration":21,"center":[0,0],"zoom":1,"angle":0})).unwrap();
        camera.animation.keys = vec![
            CameraKey {
                optics: None,
                frame: 10,
                center: [100., 100.],
                zoom: 2.,
                angle: 0.,
            },
            CameraKey {
                optics: None,
                frame: 20,
                center: [200., 200.],
                zoom: 3.,
                angle: 0.,
            },
        ]
        .into();
        camera.animation.curve.absolute_span = 21;
        camera.animation.curve.absolute = vec![crate::property_channels::Channel {
            property: 0,
            interpolation: crate::property_channels::Interpolation::Linear,
            keys: vec![
                crate::property_channels::Key {
                    frame: 0,
                    value: 50.,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                },
                crate::property_channels::Key {
                    frame: 20,
                    value: 250.,
                    incoming: 0.,
                    outgoing: 0.,
                    linked: true,
                },
            ]
            .into(),
            ..Default::default()
        }]
        .into();
        assert_eq!(camera_at(&camera, 0).center[0], 50.);
        assert_eq!(camera_at(&camera, 10).center[0], 150.);
        assert_eq!(camera_at(&camera, 15).center[0], 200.);
        assert_eq!(camera_at(&camera, 20).center[0], 250.);
        assert_eq!(camera_at(&camera, 10).center[1], 100.);
    }
}
