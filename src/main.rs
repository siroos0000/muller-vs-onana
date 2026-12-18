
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
    let muller_texture = load_texture("assets/muller.png").await.unwrap();
    let onana_texture = load_texture("assets/onana.png").await.unwrap();
    let ball_texture = load_texture("assets/ball.png").await.unwrap();

    muller_texture.set_filter(FilterMode::Nearest);
    onana_texture.set_filter(FilterMode::Nearest);
    ball_texture.set_filter(FilterMode::Nearest);

    let mut ball_velocity = vec2(0.0, 0.0);
    let mut muller_velocity = vec2(0.0, 0.0);

    let mut mullrpose = vec2(390.0, 750.0);
    let mut ballpos = vec2(400.0, 600.0);
    let goalpos = vec2(225.0, 70.0);
    let mut onanapose = vec2(305.0, 100.0);

    let mut is_shooting = false;
    let mut is_muller_shooting = false;

    let mut game_over = false;
    let mut end_message = "";

    let mut onana_speed = 400.0;

    let mut onana_dive_timer = 0.0;
    let mut onana_dive_direction = 0.0;
    let mut onana_dive_used = false;

    loop {
        let dt = get_frame_time();

        if game_over && is_key_pressed(KeyCode::Space) {
            ballpos = vec2(400.0, 600.0);
            mullrpose = vec2(390.0, 750.0);
            onanapose = vec2(305.0, 100.0);

            ball_velocity = vec2(0.0, 0.0);
            muller_velocity = vec2(0.0, 0.0);

            onana_speed = 400.0;
            onana_dive_timer = 0.0;
            onana_dive_direction = 0.0;
            onana_dive_used = false;

            is_shooting = false;
            is_muller_shooting = false;

            game_over = false;
            end_message = "";
        }

        if !game_over {
            if !is_muller_shooting {
                mullrpose.x = 800.0 - mouse_position().0 - 80.0;
                mullrpose.x = mullrpose.x.clamp(210.0, 500.0);
            }


            if is_mouse_button_pressed(MouseButton::Left)
                && !is_muller_shooting
                && !is_shooting
            {
                let mouse_pos = vec2(mouse_position().0, mouse_position().1);

                let direction = (mouse_pos - ballpos).normalize();
                ball_velocity = direction * 500.0;

                let muller_to_ball = (ballpos - mullrpose).normalize();
                muller_velocity = muller_to_ball * 80.0;

                is_muller_shooting = true;

                onana_dive_used = false;
                onana_dive_timer = 0.0;
            }
            if is_muller_shooting {
                mullrpose += muller_velocity * dt;
            }

            let distance = mullrpose.distance(ballpos);

            if is_muller_shooting && distance <= 50.0 {
                is_muller_shooting = false;
                is_shooting = true;
                muller_velocity = vec2(0.0, 0.0);
            }

            if is_shooting {
                ballpos += ball_velocity * dt;
            }

            if is_shooting
                && !onana_dive_used
                && ballpos.y <= 300.0
                && ballpos.y > 100.0
            {
                let ball_center = ballpos.x + 15.0;
                let onana_center = onanapose.x + 30.0;

                if ball_center > onana_center {
                    onana_dive_direction = 1.0;
                } else {
                    onana_dive_direction = -1.0;
                }

                onana_dive_timer = 0.25;
                onana_dive_used = true;
            }

            if onana_dive_timer > 0.0 {
                onanapose.x += onana_dive_direction * 180.0 * dt;
                onana_dive_timer -= dt;
            } else {
                onanapose.x += onana_speed * dt;
            }

            if onanapose.x >= 515.0 {
                onanapose.x = 515.0;
                onana_speed = -400.0;
            }

            if onanapose.x <= 225.0 {
                onanapose.x = 225.0;
                onana_speed = 400.0;
            }

            let is_save =
                ballpos.x + 30.0 >= onanapose.x
                    && ballpos.x <= onanapose.x + 60.0
                    && ballpos.y + 30.0 >= onanapose.y
                    && ballpos.y <= onanapose.y + 60.0;

            let is_goal =
                ballpos.x + 30.0 >= goalpos.x
                    && ballpos.x <= goalpos.x + 350.0
                    && ballpos.y + 30.0 >= goalpos.y
                    && ballpos.y <= goalpos.y + 70.0;

            if is_shooting && is_save {
                game_over = true;
                end_message = "SAVED!";
            } else if is_shooting && is_goal {
                game_over = true;
                end_message = "GOAL!";
            }

            if ballpos.y < 0.0 || ballpos.y > 900.0
                || ballpos.x < 0.0 || ballpos.x > 800.0
            {
                if is_shooting {
                    game_over = true;
                    end_message = "MISSED!";
                }
            }
        }

        clear_background(GREEN);
        draw_rectangle(
            goalpos.x,
            goalpos.y,
            350.0,
            70.0,
            GRAY,
        );


        draw_texture_ex(
            &ball_texture,
            ballpos.x,
            ballpos.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(30.0, 30.0)),
                ..Default::default()
            },
        );


        draw_texture_ex(
            &muller_texture,
            mullrpose.x,
            mullrpose.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(80.0, 80.0)),
                ..Default::default()
            },
        );


        draw_texture_ex(
            &onana_texture,
            onanapose.x,
            onanapose.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(60.0, 60.0)),
                ..Default::default()
            },
        );


        if game_over {
            draw_rectangle(150.0, 380.0, 500.0, 180.0, DARKGRAY);

            let text_size = measure_text(end_message, None, 50, 1.0);

            draw_text(
                end_message,
                400.0 - text_size.width / 2.0,
                450.0,
                50.0,
                YELLOW,
            );

            draw_text(
                "Press SPACE to restart",
                290.0,
                510.0,
                25.0,
                WHITE,
            );
        }

        next_frame().await;
    }
}
