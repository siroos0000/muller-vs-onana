use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Muller Vs Onana".to_owned(),
        window_width: 800,
        window_height: 900,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut ball_velocity = vec2(0.0, 0.0);
    let mut muller_velocity = vec2(0.0, 0.0);
    let mut mullrpose = vec2(390.0, 750.0);
    let mut ballpos = vec2(400.0, 600.0);
    let  goalpos = vec2(300.0, 70.0);
    let mut is_shooting = false;
    let  mut is_muller_shooting = false;

    loop {
        clear_background(GREEN);
        draw_rectangle(ballpos.x, ballpos.y, 30.0, 30.0, WHITE);
        draw_rectangle(mullrpose.x, mullrpose.y, 80.0, 80.0, RED);
        draw_rectangle(goalpos.x, goalpos.y, 250.0, 70.0, GRAY);
        let distance = mullrpose.distance(ballpos);
        let is_goal = ballpos.x + 30.0 >= goalpos.x
            && ballpos.x <= goalpos.x + 300.0
            && ballpos.y + 30.0 >= goalpos.y
            && ballpos.y <= goalpos.y + 70.0;
        if !is_muller_shooting
        {
            mullrpose.x = 800.0 - mouse_position().0 - 80.0;
            mullrpose.x = mullrpose.x.clamp(210.0, 500.0);
        }
        if is_mouse_button_pressed(MouseButton::Left) && !is_muller_shooting {
            let mouse_pos = vec2(mouse_position().0, mouse_position().1);

            let direction = (mouse_pos - ballpos).normalize();

            ball_velocity = direction * 500.0;
            let mullertoball = (ballpos - mullrpose).normalize();
            muller_velocity = mullertoball * 80.0;
            is_muller_shooting = true;
        }
        if is_muller_shooting {
            mullrpose += muller_velocity * get_frame_time();
        }

        if distance <= 50.0 {
            is_muller_shooting = false;
            is_shooting = true;
            muller_velocity = vec2(0.0, 0.0);
        }
     if is_shooting {
         ballpos += ball_velocity * get_frame_time();
     }
       if is_goal {
           is_shooting = false;
           ball_velocity = vec2(0.0, 0.0);
          
       }

        next_frame().await;

    }

}