// release builds open just the window on Windows, not a console next to it
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use {
    bevy::{
        math::DVec2,
        prelude::*,
        render::{
            render_asset::RenderAssetUsages,
            render_resource::{Extent3d, TextureDimension, TextureFormat},
        },
        window::{WindowMode, WindowResolution},
    },
    rayon::prelude::*,
};

const WINDOW_WIDTH: usize = 1280;
const WINDOW_HEIGHT: usize = 720;
const BASE_ITERATION_CAP: usize = 200;
const ZOOM_LEVELS_PER_DOUBLING: f64 = 10.;
const ITERATION_CAP_LIMIT: usize = 5000;
// radius 256: smooth coloring is only accurate once z is well past 2
const ESCAPE_RADIUS_SQUARED: f64 = 65536.;
// past ~40 halvings the pixel spacing nears f64's precision and the image breaks into blocks
const MIN_ZOOM_LEVEL: i32 = -3;
const MAX_ZOOM_LEVEL: i32 = 40;
const START_PIXELS_PER_UNIT: f64 = 150.;
const PAN_STEP_PIXELS: f64 = 100.;
const COLOR_PALETTE: [Color; 6] = [
    Color::RED,
    Color::ORANGE,
    Color::YELLOW,
    Color::GREEN,
    Color::BLUE,
    Color::PURPLE,
];
const PALETTE_CYCLE: f64 = 64.;

#[derive(Resource)]
struct Canvas(Handle<Image>);

#[derive(Resource)]
struct View {
    center: DVec2,
    scale: f64,
    zoom_level: i32,
}

impl Default for View {
    fn default() -> Self {
        View {
            center: DVec2::new(-0.75, 0.),
            scale: 1. / START_PIXELS_PER_UNIT,
            zoom_level: 0,
        }
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32),
                title: String::from("Mandelbrot Set"),
                mode: WindowMode::Windowed,
                position: WindowPosition::Centered(MonitorSelection::Primary),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (handle_input, render).chain())
        .run();
}

fn setup(mut cmds: Commands, mut imgs: ResMut<Assets<Image>>) {
    let img = Image::new_fill(
        Extent3d {
            width: WINDOW_WIDTH as u32,
            height: WINDOW_HEIGHT as u32,
            ..default()
        },
        TextureDimension::D2,
        &COLOR_PALETTE[0].as_rgba_u8(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let img_handle = imgs.add(img);
    cmds.insert_resource(Canvas(img_handle.clone()));
    cmds.init_resource::<View>();
    cmds.spawn(SpriteBundle {
        texture: img_handle.clone_weak(),
        ..default()
    });
    cmds.spawn(Camera2dBundle::default());
}

/*
f : C  -> C
    z |-> z^2 + c
*/
fn mandelbrot_function(z: DVec2, c: DVec2) -> DVec2 {
    /*
    z^2 = (a + i*b)^2
        = (a + i*b)(a + i*b)
        = a^2 + i*2*a*b - b^2
        = (a^2 - b^2) + i*2*a*b <=> <x^2 - y^2, 2*x*y>
    */
    DVec2::new(z.x * z.x - z.y * z.y, 2. * z.x * z.y) + c
}

fn calculate_color(n: usize, z: DVec2, iteration_cap: usize) -> Color {
    // never escaped: inside the set
    if n >= iteration_cap {
        return Color::BLACK;
    }
    // n plus how far past the escape radius z landed, so colors blend instead of stepping
    let smooth_n = (n + 2) as f64 - z.length_squared().log2() / ESCAPE_RADIUS_SQUARED.log2();
    let palette_pos = smooth_n % PALETTE_CYCLE / PALETTE_CYCLE * COLOR_PALETTE.len() as f64;
    let (idx, fract) = (palette_pos.trunc() as usize, palette_pos.fract() as f32);
    let next = (idx + 1) % COLOR_PALETTE.len();
    Color::rgb(
        f32::lerp(COLOR_PALETTE[idx].r(), COLOR_PALETTE[next].r(), fract),
        f32::lerp(COLOR_PALETTE[idx].g(), COLOR_PALETTE[next].g(), fract),
        f32::lerp(COLOR_PALETTE[idx].b(), COLOR_PALETTE[next].b(), fract),
    )
}

fn render(view: Res<View>, mut imgs: ResMut<Assets<Image>>, canvas: Res<Canvas>) {
    // nothing moved, so the last frame's image is still right
    if !view.is_changed() {
        return;
    }
    let Some(img) = imgs.get_mut(canvas.0.clone_weak()) else {
        return;
    };
    let iteration_cap = ((BASE_ITERATION_CAP as f64
        * 2f64.powf(view.zoom_level.max(0) as f64 / ZOOM_LEVELS_PER_DOUBLING))
        as usize)
        .min(ITERATION_CAP_LIMIT);
    img.data.clear();
    img.data.par_extend(
        (0..WINDOW_WIDTH * WINDOW_HEIGHT)
            .into_par_iter()
            .map(|i| (i % WINDOW_WIDTH, i / WINDOW_WIDTH))
            .map(|(x, y)| {
                let c = DVec2::new(
                    view.center.x + (x as f64 - WINDOW_WIDTH as f64 / 2.) * view.scale,
                    view.center.y + (WINDOW_HEIGHT as f64 / 2. - y as f64) * view.scale,
                );
                let mut z = DVec2::ZERO;
                let mut n = 0;
                while {
                    n += 1;
                    z = mandelbrot_function(z, c);
                    z.length_squared() <= ESCAPE_RADIUS_SQUARED && n <= iteration_cap
                } {}
                calculate_color(n - 1, z, iteration_cap).as_rgba_u8()
            })
            .flatten(),
    );
}

fn handle_input(
    mut view: ResMut<View>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    let pan_step = view.scale * PAN_STEP_PIXELS;

    if mouse.just_pressed(MouseButton::Left) {
        if let Some(cursor) = windows
            .get_single()
            .ok()
            .and_then(|window| window.cursor_position())
            .map(DVec2::from)
        {
            view.center.x += (cursor.x - WINDOW_WIDTH as f64 / 2.) * view.scale;
            view.center.y += (WINDOW_HEIGHT as f64 / 2. - cursor.y) * view.scale;
        }
    }

    if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::Numpad8]) {
        view.center.y += pan_step;
    }
    if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::Numpad2]) {
        view.center.y -= pan_step;
    }
    if keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::Numpad4]) {
        view.center.x -= pan_step;
    }
    if keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::Numpad6]) {
        view.center.x += pan_step;
    }
    if keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd])
        && view.zoom_level < MAX_ZOOM_LEVEL
    {
        view.scale /= 2.;
        view.zoom_level += 1;
    }
    if keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract])
        && view.zoom_level > MIN_ZOOM_LEVEL
    {
        view.scale *= 2.;
        view.zoom_level -= 1;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *view = View::default();
    }
}