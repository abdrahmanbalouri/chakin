use macroquad::prelude::*;

const MAX_STEPS: usize = 7;
const POINT_RADIUS: f32 = 6.0;

#[macroquad::main("Chaikin Algorithm")]
async fn main() {
    let mut control_points: Vec<Vec2> = Vec::new();
    let mut animated_points: Vec<Vec2> = Vec::new();

    let mut animating = false;
    let mut step = 0;
    let mut timer = 0.0;

    let mut dragged_point: Option<usize> = None;

    loop {
        clear_background(BLACK);

        // Quit
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Clear screen (Bonus)
        if is_key_pressed(KeyCode::C) {
            control_points.clear();
            animated_points.clear();
            animating = false;
            step = 0;
        }

        // Mouse position
        let mouse = vec2(mouse_position().0, mouse_position().1);

        // Drag points (Bonus)
        if is_mouse_button_pressed(MouseButton::Left) {
            for (i, p) in control_points.iter().enumerate() {
                if p.distance(mouse) < POINT_RADIUS {
                    dragged_point = Some(i);

                    break;
                }
            }

            if dragged_point.is_none() {
                control_points.push(mouse);
            }
        }

        if is_mouse_button_down(MouseButton::Left) {
            if let Some(i) = dragged_point {
                control_points[i] = mouse;
            }
        }

        if is_mouse_button_released(MouseButton::Left) {
            dragged_point = None;
        }

        // Start animation
        if is_key_pressed(KeyCode::Enter) && control_points.len() >= 2 {
            animating = true;
            animated_points = control_points.clone();
            step = 0;
            timer = 0.0;
        }

        // Animation logic
        if animating && control_points.len() > 2 {
            timer += get_frame_time();

            if timer > 0.3 {
                timer = 0.0;

                if step < MAX_STEPS {
                    animated_points = chaikin(&animated_points);
                    step += 1;
                } else {
                    animated_points = control_points.clone();
                    step = 0;
                }
            }
        }

        // Draw control polygon
      if !animating {
    draw_polyline(&control_points, WHITE);
}

       //Draw animated curve
        
         if animated_points.len() > 1 {
            draw_polyline(&animated_points, BROWN);
        }

        // Draw control points
        for p in &control_points {
            draw_circle(p.x, p.y, POINT_RADIUS, RED);
        }

        draw_text(
            "Left Click: Add/Drag Points | Enter: Animate | C: Clear | Esc: Quit",
            10.0,
            20.0,
            20.0,
            DARKGRAY,
        );

        next_frame().await;
    }
}

fn chaikin(points: &Vec<Vec2>) -> Vec<Vec2> {
    if points.len() < 3 {
        return points.clone();
    }

    let mut new_points = Vec::new();

    new_points.push(points[0]);

    for i in 0..points.len() - 1 {
        let p0 = points[i];
        let p1 = points[i + 1];

        let q = p0 * 0.75 + p1 * 0.25;
        let r = p0 * 0.25 + p1 * 0.75;

        new_points.push(q);
        new_points.push(r);
    }

    new_points.push(*points.last().unwrap());

    new_points
}


fn draw_polyline(points: &[Vec2], color: Color) {
    for i in 0..points.len().saturating_sub(1) {
        draw_line(
            points[i].x,
            points[i].y,
            points[i + 1].x,
            points[i + 1].y,
            2.0,
            color,
        );
    }
}