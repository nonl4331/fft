use eframe::egui;
use egui_plot::{HoverPosition, Legend, Line, Plot, PlotPoints};

fn main() -> eframe::Result {
    /*let mut reader = hound::WavReader::open("sound1.wav").unwrap();
    let samples: Vec<_> = reader
        .samples::<i16>()
        .map(|v| v.unwrap() as f64 / i16::MAX as f64)
        .collect();
    let sample_wl = 1.0 / reader.spec().sample_rate as f64;
    let x = (0..samples.len()).map(|i| i as f64 * sample_wl);
    let y = samples;
    let sample_num = reader.spec().sample_rate as usize / 100;
    let points: Vec<[f64; 2]> = x.zip(y.iter().cloned()).map(|(x, y)| [x, y]).take(sample_num).collect();*/

    const N: usize = 10000;
    let domain = 30.0;
    let x: Vec<f64> = (0..N).map(|i| i as f64 / N as f64 * domain).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|x| (5.0 * x).sin() + (3.0 * x).sin())
        .collect();
    let points: Vec<[f64; 2]> = x
        .iter()
        .cloned()
        .zip(y.iter().cloned())
        .map(|(x, y)| [x, y])
        .collect();

    // DFT
    let dt = domain / N as f64;
    let freq_domain = 10.0;
    let f: Vec<f64> = (0..N).map(|i| i as f64 / N as f64 * freq_domain).collect();
    // use entire time domain
    let gf: Vec<f64> = f.iter().cloned().map(|f| {
        points.iter().cloned().map(|[t, gt]| gt * (std::f64::consts::TAU * f * t).cos() * dt).sum::<f64>()
    }).collect();
    let gfi: Vec<f64> = f.iter().cloned().map(|f| {
        points.iter().cloned().map(|[t, gt]| gt * (-std::f64::consts::TAU * f * t).sin() * dt).sum::<f64>()
    }).collect();



    let freq = f.iter().cloned().zip(gf.iter().cloned()).map(|(x, y)| [x, y]).collect();
    let freqi = f.iter().cloned().zip(gfi.iter().cloned()).map(|(x, y)| [x, y]).collect();
    let gfm = gf.into_iter().zip(gfi).map(|(r, i)| (r*r + i*i).sqrt());
    let freqm = f.into_iter().zip(gfm).map(|(x, y)| [x, y]).collect();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "FT playground",
        options,
        Box::new(|_| Ok(Box::new(App::new(points, freq, freqi, freqm)))),
    )
}

struct App {
    points: Vec<[f64; 2]>,
    freq: Vec<[f64; 2]>,
    freqi: Vec<[f64; 2]>,
    freqm: Vec<[f64; 2]>,
}
impl App {
    pub fn new(points: Vec<[f64; 2]>, freq: Vec<[f64; 2]>, freqi: Vec<[f64; 2]>, freqm: Vec<[f64; 2]>) -> Self {
        Self { points, freq, freqi, freqm  }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let label_formatter = |pos: &HoverPosition| match pos {
                HoverPosition::NearDataPoint { position, .. } => Some(format!("({:.2}, {:.2})", position.x, position.y)),
                _ => None,
            };
            ui.columns(2, |cols| {
                cols[0].label("raw signal");
                Plot::new("sound").label_formatter(label_formatter).show(&mut cols[0], |plot_ui| {
                    plot_ui.line(Line::new(
                        "some line",
                        PlotPoints::from(self.points.clone()),
                    ))
                });
                cols[1].label("DFT");
                Plot::new("sound2").label_formatter(label_formatter).legend(Legend::default()).show(&mut cols[1], |plot_ui| {
                    plot_ui.line(Line::new("Real", PlotPoints::from(self.freq.clone())));
                    plot_ui.line(Line::new("Imaginary", PlotPoints::from(self.freqi.clone())));
                    plot_ui.line(Line::new("Magnitude", PlotPoints::from(self.freqm.clone())));
                });
            });
        });
    }
}
