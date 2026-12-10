use eframe::egui::{
    self, Color32, ColorImage, Context, Id, Painter, Pos2, Rect, TextureHandle, Vec2, pos2, vec2,
};

const SIZE: usize = 512;
const MASK: &[u8; SIZE * SIZE] = include_bytes!("../assets/preview-icons.mask");

#[derive(Clone, Copy)]
pub enum Icon {
    Mark = 0,
    Home = 1,
    Activity = 2,
    Artifacts = 3,
    Automations = 4,
    Resources = 5,
    Agents = 6,
    Skills = 7,
    Tools = 8,
    Connections = 9,
    Browser = 10,
    Data = 11,
    Security = 12,
    Settings = 13,
    User = 14,
    PanelClose = 16,
    PanelOpen = 17,
    Layers = 18,
    Search = 19,
    Sun = 20,
    Moon = 21,
    Down = 22,
    Next = 23,
    Back = 24,
    Arrow = 25,
    Play = 26,
    Alert = 27,
    Calendar = 28,
    CheckCircle = 29,
    Check = 30,
    Folder = 31,
    Plus = 32,
    Trash = 33,
    Grid = 34,
    Chat = 35,
}

impl Icon {
    pub fn page(page: &str) -> Self {
        match page {
            "Activity" => Self::Activity,
            "Artifacts" | "Library" => Self::Artifacts,
            "Automations" => Self::Automations,
            "Resources" => Self::Resources,
            "Agents" => Self::Agents,
            "Skills" => Self::Skills,
            "Tools" => Self::Tools,
            "Connections" => Self::Connections,
            "Browser Sessions" => Self::Browser,
            "Data" | "Memory" => Self::Data,
            "Security" => Self::Security,
            "Settings" | "Manage" => Self::Settings,
            "Profile" => Self::User,
            _ => Self::Home,
        }
    }

    fn uv(self) -> Rect {
        let cell = 1.0 / 8.0;
        let index = self as usize;
        Rect::from_min_size(
            pos2((index % 8) as f32 * cell, (index / 8) as f32 * cell),
            Vec2::splat(cell),
        )
    }
}

pub fn install(ctx: &Context) {
    let pixels = MASK
        .iter()
        .map(|alpha| Color32::from_white_alpha(*alpha))
        .collect();
    let texture = ctx.load_texture(
        "Wayfinder SVG icon coverage",
        ColorImage::new([SIZE, SIZE], pixels),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(Id::new("Wayfinder icons"), texture));
    let companion = ctx.load_texture(
        "Wayfinder companion",
        ColorImage::from_rgba_unmultiplied([80, 80], include_bytes!("../assets/companion.rgba")),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(Id::new("Wayfinder companion"), companion));
}

pub fn companion(ctx: &Context) -> egui::TextureId {
    ctx.data(|data| data.get_temp::<TextureHandle>(Id::new("Wayfinder companion")))
        .expect("configure_ui installs Wayfinder companion")
        .id()
}
fn texture(ctx: &Context) -> egui::TextureId {
    ctx.data(|data| data.get_temp::<TextureHandle>(Id::new("Wayfinder icons")))
        .expect("configure_ui installs Wayfinder icons")
        .id()
}

pub fn image(ctx: &Context, icon: Icon, size: f32, tint: Color32) -> egui::Image<'static> {
    egui::Image::new((texture(ctx), vec2(size, size)))
        .uv(icon.uv())
        .tint(tint)
}

pub fn paint(painter: &Painter, icon: Icon, center: Pos2, size: f32, tint: Color32) {
    painter.image(
        texture(painter.ctx()),
        Rect::from_center_size(center, Vec2::splat(size)),
        icon.uv(),
        tint,
    );
}

pub fn paint_rotated(
    painter: &Painter,
    icon: Icon,
    center: Pos2,
    size: f32,
    angle: f32,
    tint: Color32,
) {
    let mut mesh = egui::Mesh::with_texture(texture(painter.ctx()));
    mesh.add_rect_with_uv(
        Rect::from_center_size(center, Vec2::splat(size)),
        icon.uv(),
        tint,
    );
    mesh.rotate(egui::emath::Rot2::from_angle(angle), center);
    painter.add(egui::Shape::mesh(mesh));
}

pub fn contours(painter: &Painter, rect: Rect, tint: Color32) {
    painter.image(
        texture(painter.ctx()),
        rect,
        Rect::from_min_max(pos2(0.0, 320.0 / SIZE as f32), pos2(1.0, 1.0)),
        tint,
    );
}
