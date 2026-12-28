//! The unfinished city on a canvas of a web page, with what the page's script needs to work it.
use controls::{Beat, Hands};
use unfinished_city_core::{sheets::SHEETS, stage::*, wallpaper::by_hand};
use wasm_bindgen::prelude::*;
use wgpu::*;

#[wasm_bindgen]
pub struct Board {
    stage: Stage,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    device: Device,
    queue: Queue,
    hands: Hands,
    beat: Beat,
    /// The share of the screen's pixels, along an edge, that the reader has chosen. 0: as many as go well.
    resolution: f32,
    border: bool,
}
controls::page_hands!(Board, hands);
controls::page_panel!(Board);

#[wasm_bindgen]
impl Board {
    /// The names of the sheets, in their order.
    pub fn names() -> Vec<String> {
        SHEETS.iter().map(|s| s.name.into()).collect()
    }

    /// Builds the city, which takes a moment, and shows it on this canvas. `calm` is for readers who asked for less motion. `lost` is
    /// called if the graphics card lets go of the page later on.
    pub async fn open(canvas: web_sys::HtmlCanvasElement, sheet: usize, calm: bool, lost: js_sys::Function) -> Result<Board, JsError> {
        std::panic::set_hook(Box::new(|p| web_sys::console::error_1(&p.to_string().into())));
        let mut wants = InstanceDescriptor::new_without_display_handle();
        wants.backends = Backends::BROWSER_WEBGPU;
        let instance = Instance::new(wants);
        let surface = instance.create_surface(SurfaceTarget::Canvas(canvas))?;
        let wants = RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance.request_adapter(&wants).await?;
        let wants =
            DeviceDescriptor { required_limits: Limits::downlevel_defaults().using_resolution(adapter.limits()), ..Default::default() };
        let (device, queue) = adapter.request_device(&wants).await?;
        let lost = OneThread(lost);
        device.set_device_lost_callback(move |_, why| lost.call(&why));

        let mut config = surface.get_default_config(&adapter, 2, 2).ok_or_else(|| JsError::new("nothing to draw on"))?;
        config.format = config.format.remove_srgb_suffix();
        let stage = Stage::new(device.clone(), queue.clone(), config.format, sheet, calm);
        Ok(Board { stage, surface, config, device, queue, hands: Hands::new(true), beat: Beat::new(60.0), resolution: 0.0, border: true })
    }

    /// Fits the drawing to the canvas: `width` x `height` pixels, `px` of them to a reference pixel, and the margins in reference pixels.
    /// `spare` above 1 leaves out more small things.
    #[allow(clippy::too_many_arguments)]
    pub fn resize(&mut self, width: u32, height: u32, px: f64, left: f64, bottom: f64, right: f64, top: f64, spare: f64) {
        let most = self.device.limits().max_texture_dimension_2d;
        let size = [width, height].map(|x| x.clamp(2, most));
        if size != [self.config.width, self.config.height] {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.device, &self.config);
        }
        self.stage.resize(Fit { size, px, grain: px, margin: [left, bottom, right, top], spare });
    }

    /// The screen shows a picture at `now`, in milliseconds. Is a drawing due for it?
    pub fn due(&mut self, now: f64) -> bool {
        self.beat.due(now).is_some()
    }
    /// Nobody was looking for a while.
    pub fn rest(&mut self) {
        self.beat.rest();
    }
    /// Lets `dt` seconds pass, and does what the hands want.
    pub fn play(&mut self, dt: f64) {
        let stick = by_hand(&mut self.stage, &self.hands.next(dt as f32));
        self.stage.step(dt, &stick);
    }
    /// Lets `dt` seconds pass. The rest is where the reader steers, each from -1 to 1.
    pub fn step(&mut self, dt: f64, ahead: f64, side: f64, rise: f64, fast: bool) {
        self.stage.step(dt, &Stick { ahead, side, rise, fast });
    }
    /// Is what the canvas shows as good as a new drawing?
    pub fn still(&mut self) -> bool {
        self.stage.still()
    }
    pub fn draw(&mut self) {
        let page = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(page) | CurrentSurfaceTexture::Suboptimal(page) => page,
            _ => return, // the next frame may have more luck
        };
        self.stage.draw(&page.texture.create_view(&Default::default()));
        self.queue.present(page);
    }

    /// The sheet on the board, and the one that is to lie there next.
    #[wasm_bindgen(getter)]
    pub fn sheet(&self) -> usize {
        self.stage.sheet()
    }
    #[wasm_bindgen(getter)]
    pub fn next(&self) -> usize {
        self.stage.turning_to()
    }
    pub fn turn_to(&mut self, sheet: usize) {
        self.stage.turn_to(sheet);
    }

    /// Puts the eye, in free flight, somewhere else in the city.
    pub fn place(&mut self, x: f64, y: f64, z: f64, yaw: f64, pitch: f64) {
        self.stage.place([x, y, z], yaw, pitch);
    }
    /// What goes on, as JSON.
    pub fn state(&self) -> String {
        let s = self.stage.state();
        let free = s.free.map_or("null".into(), |c| format!("{:?}", [c.p[0], c.p[1], c.p[2], c.yaw, c.pitch]));
        let phase = format!("{:?}", s.phase).to_lowercase();
        format!(
            r#"{{"phase":"{phase}","drawn":{},"time":{},"yaw":{},"zoom":{},"sun":{},"turning":{},"free":{free}}}"#,
            s.drawn, s.time, s.yaw, s.zoom, s.sun, s.turning
        )
    }

    /* ---------------- for tests ---------------- */

    /// Holds a sheet as it is so many seconds in and so far drawn.
    pub fn show(&mut self, sheet: usize, t: f64, drawn: f64) {
        self.stage.show(sheet, t, drawn);
    }
    /// Draws what is behind other things as well.
    pub fn see_all(&mut self, on: bool) {
        self.stage.engine.sees_all = on;
    }
    /// How many groups of faces, strokes, people and leaves were drawn last.
    pub fn groups(&self) -> Vec<usize> {
        self.stage.engine.groups().to_vec()
    }

    /* ---------------- for the reader ---------------- */

    /// The reader did something.
    pub fn touch(&mut self) {
        self.stage.touch();
    }
    /// Turns the head by a drag of so many page heights, or by a pinch or the wheel looks closer.
    pub fn look(&mut self, across: f64, up: f64) {
        let fov = self.stage.fov() * 1.05;
        self.stage.look(across * fov, up * fov);
    }
    pub fn zoom(&mut self, by: f64) {
        self.stage.zoom(by);
    }
    /// Leaves the sheet's own camera for free flight. False if that has happened already.
    pub fn loosen(&mut self) -> bool {
        self.stage.loosen()
    }
    /// Tells the clocks in the city what time it is, from 0 to 24.
    pub fn tell_time(&mut self, hour: f64) {
        self.stage.tell_time(hour);
    }
    #[wasm_bindgen(getter)]
    pub fn holds(&self) -> bool {
        self.stage.holds
    }
    #[wasm_bindgen(setter)]
    pub fn set_holds(&mut self, on: bool) {
        self.stage.holds = on;
    }
    #[wasm_bindgen(getter)]
    pub fn flies(&self) -> bool {
        self.stage.flies
    }
    #[wasm_bindgen(setter)]
    pub fn set_flies(&mut self, on: bool) {
        self.stage.flies = on;
    }
    #[wasm_bindgen(getter)]
    pub fn boils(&self) -> bool {
        self.stage.boils
    }
    #[wasm_bindgen(setter)]
    pub fn set_boils(&mut self, on: bool) {
        self.stage.boils = on;
    }
    #[wasm_bindgen(setter)]
    pub fn set_flocks(&mut self, on: bool) {
        self.stage.set_flocks(on);
    }
    #[wasm_bindgen(getter)]
    pub fn night(&self) -> bool {
        self.stage.night()
    }
    #[wasm_bindgen(setter)]
    pub fn set_night(&mut self, on: bool) {
        self.stage.set_night(on);
    }
}

impl controls::Panel for Board {
    fn set(&mut self, id: &str, value: f32) {
        let (s, on) = (&mut self.stage, value >= 0.5);
        match id {
            "sheet" if (0.0..SHEETS.len() as f32).contains(&value) => s.turn_to(value as usize),
            "turns" => s.stays = on, // the first choice is that they turn
            "night" => s.set_night(on),
            "flip" => s.boils = on,
            "border" => {
                self.border = !on; // here, too, the first one is to have it
                s.set_border(self.border);
            }
            "hold" => s.holds = on,
            "fly" => {
                if on {
                    s.loosen();
                    s.holds = false;
                }
                s.flies = on;
            }
            "rate" => self.beat.rate = value.max(0.0),
            "resolution" => self.resolution = value.clamp(0.0, 1.0),
            _ => {}
        }
        self.stage.touch();
    }

    fn act(&mut self, id: &str, _luck: f32) {
        if id == "sun" {
            self.stage.move_sun();
            self.stage.touch();
        }
    }

    fn get(&self, id: &str) -> Option<f32> {
        let s = &self.stage;
        Some(match id {
            "sheet" if s.roams() && s.sheet() == s.turning_to() => -1.0,
            "sheet" => s.turning_to() as f32,
            "turns" => s.stays.into(),
            "night" => s.night().into(),
            "flip" => s.boils.into(),
            "border" => (!self.border).into(),
            "hold" => s.holds.into(),
            "fly" => s.flies.into(),
            "sun" => 1.0,
            "rate" => self.beat.rate,
            "resolution" => self.resolution,
            _ => return None,
        })
    }
}

/// A page has a single thread, so nothing is ever sent between two.
struct OneThread(js_sys::Function);
unsafe impl Send for OneThread {}
impl OneThread {
    fn call(&self, why: &str) {
        let _ = self.0.call1(&JsValue::NULL, &why.into());
    }
}
