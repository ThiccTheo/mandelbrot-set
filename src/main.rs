use {
    bevy::{
        diagnostic::FrameTimeDiagnosticsPlugin,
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

const WINDOW_WIDTH: usize = 512;
const WINDOW_HEIGHT: usize = 512;
const BASE_ITERATIONS: usize = 50;
const DEFAULT_ZOOM: f64 = 100.;
const COLOR_PALETTE: [Color; 6] = [
    Color::RED,
    Color::ORANGE,
    Color::YELLOW,
    Color::GREEN,
    Color::BLUE,
    Color::PURPLE,
];

#[derive(Resource, Deref, DerefMut)]
struct Visual(Handle<Image>);

#[derive(Resource)]
struct View {
    center: DVec2,
    scale: f64,
    zoom_level: i32,
}

impl Default for View {
    fn default() -> Self {
        View {
            center: DVec2::ZERO,
            scale: 1. / DEFAULT_ZOOM,
            zoom_level: 0,
        }
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    resolution: WindowResolution::new(WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32),
                    title: String::from("Mandelbrot Set"),
                    mode: WindowMode::Windowed,
                    position: WindowPosition::Centered(MonitorSelection::Primary),
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin,
        ))
        .add_systems(Startup, init)
        .add_systems(Update, (move_camera, color_pixels_in_viewport).chain())
        .run();
}

fn init(mut cmds: Commands, mut imgs: ResMut<Assets<Image>>) {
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
    cmds.insert_resource(Visual(img_handle.clone()));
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

fn calculate_color(n: usize, max_iterations: usize) -> Color {
    let idx_with_fract = (COLOR_PALETTE.len() - 1) as f32 * n as f32 / max_iterations as f32;
    let (idx, fract) = (idx_with_fract.trunc() as usize, idx_with_fract.fract());
    if idx == COLOR_PALETTE.len() - 1 {
        Color::BLACK
    } else {
        Color::rgb(
            f32::lerp(COLOR_PALETTE[idx].r(), COLOR_PALETTE[idx + 1].r(), fract),
            f32::lerp(COLOR_PALETTE[idx].g(), COLOR_PALETTE[idx + 1].g(), fract),
            f32::lerp(COLOR_PALETTE[idx].b(), COLOR_PALETTE[idx + 1].b(), fract),
        )
    }
}

fn color_pixels_in_viewport(view: Res<View>, mut imgs: ResMut<Assets<Image>>, visual: Res<Visual>) {
    let Some(img) = imgs.get_mut(visual.0.clone_weak()) else {
        return;
    };
    let max_iterations = BASE_ITERATIONS + 20 * view.zoom_level.max(0) as usize;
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
                    z.length_squared() <= 4. && n <= max_iterations
                } {}
                calculate_color(n - 1, max_iterations).as_rgba_u8()
            })
            .flatten(),
    );
}

fn move_camera(mut view: ResMut<View>, kb: Res<ButtonInput<KeyCode>>) {
    let xlation_amt = view.scale * DEFAULT_ZOOM;

    if kb.just_pressed(KeyCode::ArrowUp) {
        view.center.y += xlation_amt;
    }
    if kb.just_pressed(KeyCode::ArrowDown) {
        view.center.y -= xlation_amt;
    }
    if kb.just_pressed(KeyCode::ArrowLeft) {
        view.center.x -= xlation_amt;
    }
    if kb.just_pressed(KeyCode::ArrowRight) {
        view.center.x += xlation_amt;
    }
    if kb.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) {
        view.scale /= 2.;
        view.zoom_level += 1;
    }
    if kb.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) {
        view.scale *= 2.;
        view.zoom_level -= 1;
    }
    if kb.just_pressed(KeyCode::KeyR) {
        *view = View::default();
    }
}
