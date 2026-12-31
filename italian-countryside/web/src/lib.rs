#![cfg(target_arch = "wasm32")]
//! Italian countryside on a canvas: gives the scene a graphics device and pictures, and passes on what the visitor does.
//! `page.js` is the other half.

use controls::{Beat, Hands, Pace, Panel, guess, page_hands, page_panel};
use italian_countryside::assets::Pictures;
use italian_countryside::gfx::Gfx;
use italian_countryside::glam::Vec2;
use italian_countryside::{Engine, HOURS, Input, Quality, Settings, VIEWS};
use js_sys::{Function, Promise};
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, ImageBitmap};
use wgpu::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(message: &str);
    #[wasm_bindgen(js_name = setTimeout)]
    fn set_timeout(f: &Function, ms: i32) -> i32;
}

/// Puts the reason for a crash in the browser's console.
#[wasm_bindgen(start)]
fn start() {
    std::panic::set_hook(Box::new(|p| error(&p.to_string())));
}

fn fail(e: impl Display) -> JsValue {
    JsError::new(&e.to_string()).into()
}

/// Frames after a break or something else that takes time: they say nothing about how fast it is.
const REST: u32 = 45;
/// Hours that pass in a second while the day passes by itself.
const DAY: f32 = 0.06;

/// The files that make up all pictures, in the order in which they are asked for.
#[wasm_bindgen]
pub fn files() -> Vec<String> {
    italian_countryside::assets::files()
}

/// How rich a picture this card should manage, from 0 to 2.
#[wasm_bindgen]
pub fn tier_of(card: &str, small: bool) -> usize {
    guess(card, small)
}

/// Lets the page draw what it has to say.
async fn breathe() {
    let _ = JsFuture::from(Promise::new(&mut |ok, _| {
        set_timeout(&ok, 0);
    }))
    .await;
}

fn settled(queue: &Queue) -> Promise {
    Promise::new(&mut |done, _| {
        queue.on_submitted_work_done(move || drop(done.call0(&JsValue::NULL)));
    })
}

/// The pictures as the page loads them: `get(file)` promises an `ImageBitmap`.
struct Page {
    get: Function,
}

impl Pictures for Page {
    async fn put(&self, file: &str, queue: &Queue, to: &Texture) {
        let got = match self.get.call1(&JsValue::NULL, &file.into()) {
            Ok(promise) => JsFuture::from(promise.unchecked_into::<Promise>()).await,
            Err(e) => Err(e),
        };
        let bitmap: ImageBitmap = match got {
            Ok(b) => b.unchecked_into(),
            // the scene can do without a picture, and the page says that one is missing
            Err(_) => return,
        };
        let from =
            CopyExternalImageSourceInfo { source: ExternalImageSource::ImageBitmap(bitmap.clone()), origin: Origin2d::ZERO, flip_y: false };
        let to_all = CopyExternalImageDestInfo {
            texture: to,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
            color_space: PredefinedColorSpace::Srgb,
            premultiplied_alpha: false,
        };
        let size = Extent3d { width: bitmap.width().min(to.width()), height: bitmap.height().min(to.height()), depth_or_array_layers: 1 };
        queue.copy_external_image_to_texture(&from, to_all, size);
        bitmap.close();
    }
}

#[wasm_bindgen]
pub struct Country {
    engine: Engine,
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    lost: Arc<AtomicBool>,
    /// The first complaint of the graphics driver.
    wrong: Arc<OnceLock<String>>,
    hands: Hands,
    /// Somebody has tapped the picture.
    tapped: bool,
    /// How the view goes on turning after a finger has let go of it, in drags a second.
    spin: Vec2,
    /// Nothing moves on by itself after a hand has let go of it.
    calm: bool,
    /// Which pictures of the screen get a frame, and with how many pixels: `pace` finds out for how many there is time.
    beat: Beat,
    pace: Pace,
    /// The canvas in pixels of the screen, and the share of them along an edge that it gets at most.
    room: ([u32; 2], f32),
    /// How rich the picture is, and what was chosen: 3 leaves it to `suits`, what this card should manage.
    tier: usize,
    asked: f32,
    suits: usize,
    /// The share of the pixels that was chosen, 0 for as many as there is time for.
    share: f32,
    /// The day passes by itself.
    passes: bool,
}

page_hands!(Country, hands);
page_panel!(Country);

#[wasm_bindgen]
impl Country {
    /// `tier`: 0 light, 1 medium, 2 full; `suits`: the one for this card. `get(file)` promises a picture, `tell(share, what)` hears how
    /// far the work is.
    pub async fn open(
        canvas: HtmlCanvasElement,
        tier: usize,
        suits: usize,
        calm: bool,
        get: Function,
        tell: Function,
    ) -> Result<Country, JsValue> {
        let size = [canvas.width().max(1), canvas.height().max(1)];
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(d);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas)).map_err(fail)?;
        let options = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&options).await.map_err(fail)?;
        let (device, queue) =
            adapter.request_device(&DeviceDescriptor { required_limits: Limits::default(), ..Default::default() }).await.map_err(fail)?;
        let lost = Arc::new(AtomicBool::new(false));
        let gone = lost.clone();
        device.set_device_lost_callback(move |why, message| {
            gone.store(true, Ordering::Relaxed);
            if why != DeviceLostReason::Destroyed {
                error(&format!("the graphics device is gone ({why:?}): {message}"));
            }
        });
        let wrong = Arc::new(OnceLock::new());
        let first = wrong.clone();
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            error(&e.to_string());
            first.get_or_init(|| e.to_string());
        }));

        // the scene writes colours as the screen wants them
        let formats = surface.get_capabilities(&adapter).formats;
        let plain = formats.into_iter().find(|f| f.remove_srgb_suffix() == *f);
        let mut config = surface.get_default_config(&adapter, size[0], size[1]).ok_or_else(|| fail("no canvas format"))?;
        config.format = plain.ok_or_else(|| fail("no plain canvas format"))?;
        config.view_formats = vec![];
        config.alpha_mode = CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);

        let quality = [Quality::low(), Quality::medium(), Quality::high()][tier.min(2)];
        let page = Page { get };
        let all = queue.clone();
        let mut engine =
            Engine::build(Gfx::new(device.clone(), queue.clone()), config.format, (size[0], size[1]), quality, &page, async |k, what| {
                let _ = tell.call2(&JsValue::NULL, &k.into(), &what.into());
                // what is given to the card at once takes memory until it is done
                let _ = JsFuture::from(settled(&all)).await;
                breathe().await;
            })
            .await;
        engine.set_calm(calm);
        // the detail is given, so the pace is asked for nothing but the number of pixels
        let mut pace = Pace::new(2, Some(2));
        pace.open(0.0);
        Ok(Country {
            engine,
            device,
            queue,
            surface,
            config,
            lost,
            wrong,
            hands: Hands::new(true),
            tapped: false,
            spin: Vec2::ZERO,
            calm,
            beat: Beat::new(60.0),
            pace,
            room: (size, 1.0),
            tier: tier.min(2),
            asked: 3.0,
            suits,
            share: 0.0,
            passes: false,
        })
    }

    /// Resolves when the graphics card has done all it was given.
    pub fn settled(&self) -> Promise {
        settled(&self.queue)
    }

    /// The browser has taken the graphics device away. Nothing is drawn any more.
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// What the graphics driver complained about first, if it did.
    pub fn wrong(&self) -> Option<String> {
        self.wrong.get().cloned()
    }

    /// Gives the graphics memory back at once. Nothing can be drawn afterwards.
    pub fn end(self) {
        self.device.destroy();
    }

    /// The canvas is so large, in pixels of the screen, and gets `most` of them at most along an edge.
    pub fn resize(&mut self, width: u32, height: u32, most: f32) {
        self.room = ([width.max(1), height.max(1)], most);
        self.pace.rest(REST);
        self.fit();
    }

    /// The size of what is drawn, and of the picture that is made of that.
    pub fn drawn(&self) -> Vec<u32> {
        let (w, h, k) = (self.config.width, self.config.height, self.engine.scale());
        vec![(w as f32 * k).round() as u32, (h as f32 * k).round() as u32, w, h]
    }

    /// The first picture, with all the pixels it may have, took so many milliseconds.
    pub fn begin(&mut self, ms: f32) {
        self.pace.aim(self.beat.goal());
        self.pace.open(ms);
        self.fit();
    }

    /// The screen shows a picture at `now`, in milliseconds. If a frame is due, returns the milliseconds since the last one.
    /// Draws fewer pixels when they come too slowly, and more when there is time again.
    pub fn due(&mut self, now: f64) -> Option<f32> {
        let ms = self.beat.due(now)?;
        self.pace.aim(self.beat.goal());
        // a longer gap was no slow frame
        if ms < 400.0 && self.pace.judge(ms, None) != controls::Change::None {
            self.fit();
        }
        Some(ms)
    }

    /// Nothing was drawn for a while: that says nothing about how fast it is.
    pub fn rest(&mut self) {
        self.beat.rest();
        self.pace.rest(REST);
    }

    /// Everything stands still, or goes on. One can still look and walk around.
    pub fn pause(&mut self) -> bool {
        self.hands.pause = !self.hands.pause;
        self.hands.pause
    }

    /// Whether somebody has tapped the picture since the last call.
    pub fn tapped(&mut self) -> bool {
        std::mem::take(&mut self.tapped)
    }

    /// How rich the picture is, and how rich it should be. If they differ, the scene has to be opened again.
    pub fn tiers(&self) -> Vec<usize> {
        vec![self.tier, if self.asked > 2.5 { self.suits } else { self.asked as usize }]
    }

    /// Does what a hand has done, and draws the scene `seconds` after the last time.
    pub fn draw(&mut self, seconds: f32) {
        use CurrentSurfaceTexture::{Lost, Outdated, Suboptimal, Success};
        let m = self.hands.next(seconds);
        self.tapped |= m.tap[2] == 1.0;
        let still = m.pause > 0;
        if m.held > 0 || m.travels() {
            self.spin = Vec2::ZERO;
        }
        if !self.calm && m.flick != [0.0; 2] {
            self.spin = Vec2::from(m.flick);
        }
        self.spin *= (-seconds * 4.5).exp();
        if self.spin.length() < 0.003 {
            self.spin = Vec2::ZERO;
        }
        // the picture stays under the finger: a drag over its shorter side turns by what one sees there
        let t = self.engine.tans();
        let angle = 2.0 * t.x.min(t.y).atan();
        let input = Input {
            walk: Vec2::from(m.walk),
            run: m.run > 0,
            rise: m.rise,
            look: (Vec2::from(m.look) + self.spin * seconds) * angle,
            zoom: m.zoom.max(0.01).ln(),
            still,
        };
        self.engine.act(&input, seconds);
        if self.passes && !still {
            let hour = self.engine.settings.hour + seconds * DAY;
            self.engine.settings.hour = if hour > *HOURS.end() { *HOURS.start() } else { hour };
        }
        match self.surface.get_current_texture() {
            Success(t) | Suboptimal(t) => {
                self.engine.render(&t.texture.create_view(&Default::default()), if still { 0.0 } else { seconds });
                self.queue.present(t);
            }
            Outdated | Lost => self.surface.configure(&self.device, &self.config),
            _ => {}
        }
    }

    /// Where the visitor is and how they look: x, y, z, yaw, pitch and angle of view, as `stand` takes them; and the number of the
    /// place, or -1.
    pub fn stands(&self) -> Vec<f32> {
        let mut all = self.engine.place().to_vec();
        all.push(self.engine.view().map_or(-1.0, |v| v as f32));
        all
    }

    /// Goes there at once.
    pub fn stand(&mut self, at: &[f32]) {
        if let Ok(at) = at[..6.min(at.len())].try_into() {
            self.engine.stand(at);
        }
    }

    /// How loud everything is here: the falls, the stream, leaves, crickets, the wheels' and the feet's metres a second, whether
    /// that is on gravel, and the wind.
    pub fn sounds(&self) -> Vec<f32> {
        let s = self.engine.sounds();
        vec![s.falls, s.brook, s.wood, s.grass, s.wheels, s.steps, s.track, self.engine.settings.wind]
    }
}

/// The ids are those of `wallpaper/scene.json`.
impl Panel for Country {
    fn set(&mut self, id: &str, value: f32) {
        if !value.is_finite() {
            return;
        }
        let on = value > 0.5;
        match id {
            "place" => self.engine.go((value.max(0.0) as usize).min(VIEWS.len() - 1)),
            "ride" => self.engine.ride(on),
            "hour" => {
                let hour = value.clamp(*HOURS.start(), *HOURS.end());
                (self.engine.settings.hour, self.passes) = (hour, false);
            }
            "passes" => self.passes = on,
            "wind" => self.engine.settings.wind = value.clamp(0.0, 1.0),
            "quality" => self.asked = value,
            "resolution" => {
                self.share = value;
                self.pace.fix((value > 0.0).then_some(value));
                self.fit();
            }
            "rate" => self.beat.rate = value.max(0.0),
            _ => {}
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let Settings { hour, wind } = self.engine.settings;
        Some(match id {
            "place" => self.engine.view().map_or(-1.0, |v| v as f32),
            "ride" => f32::from(self.engine.riding()),
            "hour" => hour,
            "passes" => f32::from(self.passes),
            "wind" => wind,
            "quality" => self.asked,
            "resolution" => self.share,
            "rate" => self.beat.rate,
            _ => return None,
        })
    }
}

impl Country {
    /// Has it drawn as large as there is time for, or as somebody chose.
    fn fit(&mut self) {
        let (room, most) = self.room;
        let share = if self.pace.fixed().is_some() { 1.0 } else { most.min(1.0) };
        let [width, height] = room.map(|n| ((n as f32 * share).round() as u32).max(1));
        if [self.config.width, self.config.height] != [width, height] {
            // this sets the size of the canvas, too
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.device, &self.config);
        }
        let usual = [0.75, 0.85, 1.0][self.tier];
        self.engine.trim(self.pace.trim());
        self.engine.resize((width, height), self.pace.fixed().unwrap_or(self.pace.scale() * usual));
    }
}
