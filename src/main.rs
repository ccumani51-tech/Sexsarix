use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "SEXARİXSTRAP".to_owned(),
        window_width: 420,
        window_height: 820,
        fullscreen: false,
        ..Default::default()
    }
}

fn clean_id(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut place_id = String::new();
    let mut job_id = String::new();
    let mut active = 0usize;
    let mut generated = String::new();
    let mut status = "Place ID ve Job ID gir.".to_string();

    loop {
        clear_background(Color::from_rgba(13, 16, 25, 255));
        let w = screen_width();
        let scale = (w / 420.0).clamp(0.75, 1.2);
        draw_text("SEXARİXSTRAP", 24.0 * scale, 54.0 * scale, 30.0 * scale, SKYBLUE);
        draw_text("ANDROID • RUST EDITION", 25.0 * scale, 78.0 * scale, 13.0 * scale, GRAY);
        let x = 22.0 * scale;
        let box_w = w - 44.0 * scale;
        draw_rectangle(x, 112.0 * scale, box_w, 90.0 * scale, Color::from_rgba(25, 31, 46, 255));
        draw_text("Sunucu bağlantısı oluştur", x + 14.0 * scale, 140.0 * scale, 19.0 * scale, WHITE);
        draw_text("Roblox Place ID ve sunucu Job ID kullanılır.", x + 14.0 * scale, 165.0 * scale, 12.0 * scale, LIGHTGRAY);
        draw_text("PLACE ID", x, 238.0 * scale, 14.0 * scale, SKYBLUE);
        let place_rect = Rect::new(x, 250.0 * scale, box_w, 52.0 * scale);
        draw_rectangle(place_rect.x, place_rect.y, place_rect.w, place_rect.h, if active == 0 { Color::from_rgba(39, 54, 78, 255) } else { Color::from_rgba(25, 31, 46, 255) });
        draw_text(if place_id.is_empty() { "Place ID gir..." } else { &place_id }, x + 12.0 * scale, 283.0 * scale, 17.0 * scale, WHITE);
        draw_text("JOB ID", x, 340.0 * scale, 14.0 * scale, SKYBLUE);
        let job_rect = Rect::new(x, 352.0 * scale, box_w, 52.0 * scale);
        draw_rectangle(job_rect.x, job_rect.y, job_rect.w, job_rect.h, if active == 1 { Color::from_rgba(39, 54, 78, 255) } else { Color::from_rgba(25, 31, 46, 255) });
        draw_text(if job_id.is_empty() { "Job ID gir..." } else { &job_id }, x + 12.0 * scale, 385.0 * scale, 17.0 * scale, WHITE);
        let gen_rect = Rect::new(x, 430.0 * scale, box_w, 54.0 * scale);
        draw_rectangle(gen_rect.x, gen_rect.y, gen_rect.w, gen_rect.h, Color::from_rgba(0, 115, 170, 255));
        draw_text("BAĞLANTI OLUŞTUR", x + 78.0 * scale, 464.0 * scale, 17.0 * scale, WHITE);
        draw_text("OLUŞAN ROBLOX LİNKİ", x, 525.0 * scale, 14.0 * scale, SKYBLUE);
        draw_rectangle(x, 540.0 * scale, box_w, 110.0 * scale, Color::from_rgba(25, 31, 46, 255));
        let shown = if generated.is_empty() { "Bağlantı burada görünecek." } else { &generated };
        draw_text(shown, x + 10.0 * scale, 568.0 * scale, 12.0 * scale, WHITE);
        draw_text("Durum: ", x, 690.0 * scale, 13.0 * scale, SKYBLUE);
        draw_text(&status, x + 55.0 * scale, 690.0 * scale, 13.0 * scale, LIGHTGRAY);
        draw_text("Not: Bu sürüm mevcut Roblox oturumunu otomatik okuyamaz.", x, 735.0 * scale, 11.0 * scale, GRAY);
        draw_text("Cookie/şifre istemez ve hesap bilgilerine erişmez.", x, 754.0 * scale, 11.0 * scale, GRAY);
        if is_mouse_button_pressed(MouseButton::Left) {
            let m = mouse_position();
            if place_rect.contains(vec2(m.0, m.1)) { active = 0; }
            if job_rect.contains(vec2(m.0, m.1)) { active = 1; }
            if gen_rect.contains(vec2(m.0, m.1)) {
                if clean_id(&place_id) && !job_id.trim().is_empty() {
                    generated = format!("roblox://experiences/start?placeId={}&gameInstanceId={}", place_id.trim(), job_id.trim());
                    status = "Link hazır. Kopyalamak için metni seç.".to_string();
                } else { status = "Place ID sayısal, Job ID dolu olmalı.".to_string(); }
            }
        }
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                let target = if active == 0 { &mut place_id } else { &mut job_id };
                if target.len() < 120 { target.push(c); }
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            let target = if active == 0 { &mut place_id } else { &mut job_id };
            target.pop();
        }
        if is_key_pressed(KeyCode::Tab) { active = (active + 1) % 2; }
        next_frame().await;
    }
}
