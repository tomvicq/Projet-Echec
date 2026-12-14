
async fn main() {
    println!("Le programme a démarré !");

    loop {
        clear_background(RED);

        draw_text("FENETRE OK", 100.0, 100.0, 40.0, WHITE);

        next_frame().await;
    }
}