use macroquad::prelude::*;
use std::fs;

const BG: Color = Color::new(0.039, 0.039, 0.043, 1.0);
const PANEL: Color = Color::new(0.067, 0.067, 0.075, 1.0);
const FIELD: Color = Color::new(0.078, 0.078, 0.086, 1.0);
const BORDER: Color = Color::new(0.153, 0.153, 0.169, 1.0);
const MUTED: Color = Color::new(0.557, 0.557, 0.576, 1.0);
const GREEN: Color = Color::new(0.290, 0.871, 0.502, 1.0);
const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);
const BLACK: Color = Color::new(0.039, 0.039, 0.043, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: "SEXARİXSTRAP".to_owned(),
        window_width: 420,
        window_height: 860,
        high_dpi: true,
        fullscreen: false,
        ..Default::default()
    }
}

fn clean_id(s: &str) -> bool {
    !s.trim().is_empty() && s.trim().chars().all(|c| c.is_ascii_digit())
}

fn rounded_rect(rect: Rect, radius: f32, fill: Color, stroke: Option<Color>) {
    let r = radius.min(rect.w * 0.5).min(rect.h * 0.5);
    draw_rectangle(rect.x + r, rect.y, rect.w - 2.0 * r, rect.h, fill);
    draw_rectangle(rect.x, rect.y + r, rect.w, rect.h - 2.0 * r, fill);
    for (cx, cy) in [
        (rect.x + r, rect.y + r),
        (rect.x + rect.w - r, rect.y + r),
        (rect.x + r, rect.y + rect.h - r),
        (rect.x + rect.w - r, rect.y + rect.h - r),
    ] {
        draw_circle(cx, cy, r, fill);
    }
    if let Some(color) = stroke {
        draw_rectangle_lines(rect.x + r, rect.y, rect.w - 2.0 * r, rect.h, 1.0, color);
        draw_rectangle_lines(rect.x, rect.y + r, rect.w, rect.h - 2.0 * r, 1.0, color);
        draw_circle_lines(rect.x + r, rect.y + r, r, 1.0, color);
        draw_circle_lines(rect.x + rect.w - r, rect.y + r, r, 1.0, color);
        draw_circle_lines(rect.x + r, rect.y + rect.h - r, r, 1.0, color);
        draw_circle_lines(rect.x + rect.w - r, rect.y + rect.h - r, r, 1.0, color);
    }
}

fn label(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font,
            font_size: size as u16,
            color,
            ..Default::default()
        },
    );
}

fn centered(text: &str, rect: Rect, size: f32, color: Color, font: Option<&Font>) {
    let dims = measure_text(text, font, size as u16, 1.0);
    label(
        text,
        rect.x + (rect.w - dims.width) * 0.5,
        rect.y + (rect.h + dims.height * 0.55) * 0.5,
        size,
        color,
        font,
    );
}

fn visible_tail(value: &str, max_chars: usize) -> &str {
    let count = value.chars().count();
    if count <= max_chars {
        value
    } else {
        let skip = count - max_chars;
        value.char_indices().nth(skip).map(|(i, _)| &value[i..]).unwrap_or(value)
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Android ships Roboto with full Turkish Latin character coverage.
    // Load it from the system font directory; retain Macroquad's fallback on other platforms.
    let font = fs::read("/system/fonts/Roboto-Regular.ttf")
        .ok()
        .and_then(|bytes| load_ttf_font_from_bytes(&bytes).ok());

    let mut place_id = String::new();
    let mut job_id = String::new();
    let mut active = 0usize;
    let mut generated = String::new();
    let mut status = "Place ID sayısal, Job ID dolu olmalı.".to_string();
    let mut copied = false;

    loop {
        clear_background(BG);
        let w = screen_width();
        let h = screen_height();
        let scale = (w / 390.0).clamp(0.82, 1.15);
        let margin = 18.0 * scale;
        let content_w = w - margin * 2.0;
        let top = 28.0 * scale;
        let font_ref = font.as_ref();

        // Header
        let logo = Rect::new(margin, top, 48.0 * scale, 48.0 * scale);
        rounded_rect(logo, 14.0 * scale, PANEL, Some(BORDER));
        label("S", logo.x + 13.0 * scale, logo.y + 34.0 * scale, 30.0 * scale, WHITE, font_ref);
        label("SEXARİXSTRAP", logo.x + logo.w + 12.0 * scale, top + 21.0 * scale, 20.0 * scale, WHITE, font_ref);
        label("Android Rust Edition", logo.x + logo.w + 13.0 * scale, top + 40.0 * scale, 11.5 * scale, MUTED, font_ref);
        let ready_w = 74.0 * scale;
        let ready = Rect::new(w - margin - ready_w, top + 8.0 * scale, ready_w, 30.0 * scale);
        rounded_rect(ready, 15.0 * scale, PANEL, Some(BORDER));
        draw_circle(ready.x + 12.0 * scale, ready.y + 15.0 * scale, 3.0 * scale, GREEN);
        label("Hazır", ready.x + 22.0 * scale, ready.y + 19.5 * scale, 11.0 * scale, WHITE, font_ref);

        // Hero card
        let hero_y = top + 68.0 * scale;
        let hero = Rect::new(margin, hero_y, content_w, 112.0 * scale);
        rounded_rect(hero, 16.0 * scale, PANEL, Some(BORDER));
        label("Sunucu Bağlantısı Oluştur", hero.x + 17.0 * scale, hero.y + 34.0 * scale, 17.0 * scale, WHITE, font_ref);
        label("Roblox Place ID ve sunucu Job ID kullanarak", hero.x + 17.0 * scale, hero.y + 61.0 * scale, 12.0 * scale, MUTED, font_ref);
        label("hızlı bağlantı üret.", hero.x + 17.0 * scale, hero.y + 79.0 * scale, 12.0 * scale, MUTED, font_ref);
        label("PRIVATE SERVER TOOL  /  01", hero.x + 17.0 * scale, hero.y + 99.0 * scale, 9.0 * scale, MUTED, font_ref);

        // Place ID input
        let fields_y = hero_y + 132.0 * scale;
        label("PLACE ID", margin + 2.0 * scale, fields_y, 11.5 * scale, MUTED, font_ref);
        let place_rect = Rect::new(margin, fields_y + 10.0 * scale, content_w, 50.0 * scale);
        rounded_rect(place_rect, 10.0 * scale, FIELD, Some(if active == 0 { Color::new(0.42, 0.42, 0.45, 1.0) } else { BORDER }));
        let place_text = if place_id.is_empty() { "Place ID gir..." } else { visible_tail(&place_id, 34) };
        label(place_text, place_rect.x + 14.0 * scale, place_rect.y + 31.0 * scale, 14.0 * scale, if place_id.is_empty() { MUTED } else { WHITE }, font_ref);

        // Job ID input
        let job_label_y = fields_y + 84.0 * scale;
        label("JOB ID", margin + 2.0 * scale, job_label_y, 11.5 * scale, MUTED, font_ref);
        let job_rect = Rect::new(margin, job_label_y + 10.0 * scale, content_w, 50.0 * scale);
        rounded_rect(job_rect, 10.0 * scale, FIELD, Some(if active == 1 { Color::new(0.42, 0.42, 0.45, 1.0) } else { BORDER }));
        let job_text = if job_id.is_empty() { "Sunucu Job ID gir..." } else { visible_tail(&job_id, 34) };
        label(job_text, job_rect.x + 14.0 * scale, job_rect.y + 31.0 * scale, 14.0 * scale, if job_id.is_empty() { MUTED } else { WHITE }, font_ref);

        // Main action
        let action_y = job_rect.y + 66.0 * scale;
        let action_rect = Rect::new(margin, action_y, content_w, 52.0 * scale);
        rounded_rect(action_rect, 11.0 * scale, WHITE, None);
        centered("↗  BAĞLANTI OLUŞTUR", action_rect, 14.0 * scale, BLACK, font_ref);

        // Result card
        let result_label_y = action_y + 79.0 * scale;
        label("OLUŞAN BAĞLANTI", margin + 2.0 * scale, result_label_y, 11.5 * scale, MUTED, font_ref);
        let result_rect = Rect::new(margin, result_label_y + 11.0 * scale, content_w, 104.0 * scale);
        rounded_rect(result_rect, 12.0 * scale, PANEL, Some(BORDER));
        if generated.is_empty() {
            label("Bağlantı burada görünecek.", result_rect.x + 14.0 * scale, result_rect.y + 31.0 * scale, 12.0 * scale, MUTED, font_ref);
            label("Place ID ve Job ID bilgilerini gir.", result_rect.x + 14.0 * scale, result_rect.y + 51.0 * scale, 11.0 * scale, MUTED, font_ref);
        } else {
            label("roblox://experiences/start", result_rect.x + 14.0 * scale, result_rect.y + 27.0 * scale, 10.5 * scale, MUTED, font_ref);
            label(&format!("?placeId={}", place_id.trim()), result_rect.x + 14.0 * scale, result_rect.y + 47.0 * scale, 10.5 * scale, WHITE, font_ref);
            label(&format!("&gameInstanceId={}", visible_tail(job_id.trim(), 27)), result_rect.x + 14.0 * scale, result_rect.y + 66.0 * scale, 10.0 * scale, WHITE, font_ref);
            let copy_rect = Rect::new(result_rect.x + result_rect.w - 98.0 * scale, result_rect.y + 73.0 * scale, 84.0 * scale, 25.0 * scale);
            rounded_rect(copy_rect, 7.0 * scale, Color::new(0.11, 0.11, 0.125, 1.0), Some(BORDER));
            centered(if copied { "KOPYALANDI" } else { "KOPYALA"}, copy_rect, 9.5 * scale, WHITE, font_ref);
        }

        // Status and privacy note
        let status_y = result_rect.y + result_rect.h + 31.0 * scale;
        draw_circle(margin + 5.0 * scale, status_y - 4.0 * scale, 3.0 * scale, if generated.is_empty() { MUTED } else { GREEN });
        label("DURUM", margin + 16.0 * scale, status_y, 10.0 * scale, MUTED, font_ref);
        label(&status, margin + 2.0 * scale, status_y + 23.0 * scale, 11.0 * scale, WHITE, font_ref);
        label("Not: Mevcut Roblox oturumunu otomatik okuyamaz.", margin + 2.0 * scale, status_y + 52.0 * scale, 10.0 * scale, MUTED, font_ref);
        label("Cookie veya şifre istemez; hesap bilgilerine erişmez.", margin + 2.0 * scale, status_y + 69.0 * scale, 10.0 * scale, MUTED, font_ref);
        label("SEXARİXSTRAP  •  v0.1.0", margin + 2.0 * scale, (h - 34.0 * scale).max(status_y + 88.0 * scale), 9.0 * scale, MUTED, font_ref);

        // Touch/mouse interaction
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let point = vec2(mx, my);
            if place_rect.contains(point) {
                active = 0;
                miniquad::window::show_keyboard(true);
                copied = false;
            } else if job_rect.contains(point) {
                active = 1;
                miniquad::window::show_keyboard(true);
                copied = false;
            } else if action_rect.contains(point) {
                miniquad::window::show_keyboard(false);
                if clean_id(&place_id) && !job_id.trim().is_empty() {
                    generated = format!(
                        "roblox://experiences/start?placeId={}&gameInstanceId={}",
                        place_id.trim(),
                        job_id.trim()
                    );
                    status = "Bağlantı başarıyla oluşturuldu.".to_string();
                    copied = false;
                } else {
                    status = "Place ID sayısal, Job ID dolu olmalı.".to_string();
                }
            } else if !generated.is_empty() {
                let copy_rect = Rect::new(result_rect.x + result_rect.w - 98.0 * scale, result_rect.y + 73.0 * scale, 84.0 * scale, 25.0 * scale);
                if copy_rect.contains(point) {
                    miniquad::window::show_keyboard(false);
                    miniquad::window::clipboard_set(&generated);
                    copied = true;
                    status = "Bağlantı panoya kopyalandı.".to_string();
                }
            }
        }

        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                let target = if active == 0 { &mut place_id } else { &mut job_id };
                if target.chars().count() < 120 {
                    target.push(c);
                    copied = false;
                }
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            let target = if active == 0 { &mut place_id } else { &mut job_id };
            target.pop();
            copied = false;
        }
        if is_key_pressed(KeyCode::Tab) {
            active = (active + 1) % 2;
        }
        next_frame().await;
    }
}
