mod query;
mod schema;

use diesel::prelude::*;
use eframe::egui;
use egui::OpenUrl;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([400.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Daily Neetcode!",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )
}

#[derive(PartialEq)]
enum Screen {
    Home,
    Add,
    Get,
}

struct MyApp {
    screen: Screen,
    title: String,
    url: String,
    difficulty: i32,
    conn: SqliteConnection,
    best: Option<(i32, String, String, i32)>,
    done_today: i64,
}

impl Default for MyApp {
    fn default() -> Self {
        let mut conn = query::establish_connection();
        let done_today = query::get_problems_done_today(&mut conn).unwrap_or(0);
        Self {
            screen: Screen::Home,
            title: String::new(),
            url: String::new(),
            difficulty: 1,
            conn,
            best: None,
            done_today,
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(
            format!("Daily Neetcode! {}/6", self.done_today)
        ));
        egui::CentralPanel::default().show(ui, |ui| match &self.screen {
            Screen::Home => {
                if ui.button("Add Problem").clicked() {
                    self.screen = Screen::Add
                }
                if ui.button("Get Problem").clicked() {
                    self.screen = Screen::Get
                }
            }
            Screen::Add => {
                ui.label("Add a new problem");
                if ui.button("Back").clicked() {
                    self.screen = Screen::Home
                }
                ui.label("Title:");
                ui.text_edit_singleline(&mut self.title);

                ui.label("URL:");
                ui.text_edit_singleline(&mut self.url);

                ui.add(egui::Slider::new(&mut self.difficulty, 1..=4).text("Difficulty"));

                if ui.button("Save").clicked() {
                    let result = query::insert_new_problem(
                        &mut self.conn,
                        &self.title,
                        &self.url,
                        self.difficulty,
                    );

                    if result.is_ok(){
                        self.title = String::new();
                        self.url = String::new();
                        self.difficulty =  1;
                    }
                    self.done_today = query::get_problems_done_today(&mut self.conn).unwrap_or(0);
                }
            }
            Screen::Get => {
                ui.label("Get a problem");
                if ui.button("Back").clicked() {
                    self.screen = Screen::Home;
                    self.best = None;
                }
                if ui.button("Get").clicked() {
                    if let Ok(rows) = query::find_best_problem(&mut self.conn) {
                        self.best = rows.into_iter().next();
                        if let Some((_, _, _, d)) = &self.best {
                            self.difficulty = *d;
                        }
                    }
                }

                if let Some((id, title, url, _difficulty)) = &self.best{
                    ui.label(format!("Title: {}", &title));
                    let open = OpenUrl {url: url.clone(), new_tab: true};
                    if ui.button("Open").clicked() {
                        ui.open_url(open);
                    }
                    ui.add(egui::Slider::new(&mut self.difficulty, 1..=4).text("Difficulty"));
                    if ui.button("Save").clicked(){
                        let _ = query::update_completed_problem(*id, self.difficulty, &mut self.conn);
                        self.done_today = query::get_problems_done_today(&mut self.conn).unwrap_or(0);
                        self.best = None;
                    }
                }

            }
        });
    }
}
