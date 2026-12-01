use deckcraft_chart_format::{Border, Color, Compound, Dash, Edit, Fill, Format, Kind, Part};
use deckcraft_model::{ShapeKind, chart::ChartType};
use egui::{ComboBox, Slider, Ui};
use serde_json::json;

use crate::SlideApp;

fn selected(app: &SlideApp) -> Option<(deckcraft_model::ShapeId, deckcraft_model::chart::Chart)> {
    let state = app.session.active()?;
    state.selected_shapes().into_iter().find_map(|shape| match &shape.kind {
        ShapeKind::Chart(chart) => Some((shape.id, (**chart).clone())),
        _ => None,
    })
}

fn chart_parts(chart: &deckcraft_model::chart::Chart) -> Vec<(Part, String)> {
    let mut parts = vec![(Part::ChartArea, tl!("Chart Area").to_owned()), (Part::PlotArea, tl!("Plot Area").to_owned())];
    if chart.title.is_some() {
        parts.push((Part::Title, tl!("Chart Title").to_owned()));
    }
    if chart.legend.is_some() {
        parts.push((Part::Legend, tl!("Legend").to_owned()));
    }
    if !matches!(chart.kind, ChartType::Pie | ChartType::Doughnut | ChartType::Funnel | ChartType::Treemap | ChartType::Sunburst) {
        parts.push((Part::CategoryAxis, tl!("Horizontal Axis").to_owned()));
        parts.push((Part::ValueAxis, tl!("Vertical Axis").to_owned()));
        if chart.gridlines {
            parts.push((Part::Gridlines, tl!("Gridlines").to_owned()));
        }
    }
    for (index, series) in chart.series.iter().enumerate().take(deckcraft_chart_format::MAX_SERIES) {
        let label = if series.name.trim().is_empty() {
            tl!("Series {n}").replace("{n}", &(index + 1).to_string())
        } else {
            series.name.clone()
        };
        parts.push((Part::Series(index), label));
    }
    parts
}

fn edit(app: &mut SlideApp, id: deckcraft_model::ShapeId, part: Part, change: Edit) {
    let (key, value) = change.to_pair();
    let _ = app.run(
        "chart.format",
        json!({"id": id.0, "part": deckcraft_chart_format::part_id(part), "edit": key, "value": value}),
    );
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Auto => "Automatic",
        Kind::None => "No fill",
        Kind::Solid => "Solid",
    }
}

fn fill_controls(
    app: &mut SlideApp,
    ui: &mut Ui,
    id: deckcraft_model::ShapeId,
    part: Part,
    fill: Fill,
    label: &'static str,
    kind_edit: fn(Kind) -> Edit,
    color_edit: fn(Color) -> Edit,
    transparency_edit: fn(f32) -> Edit,
) {
    ui.label(tl!(label));
    let mut kind = fill.kind();
    ComboBox::from_id_salt(("chart-format-fill-kind", id.0, deckcraft_chart_format::part_id(part), label))
        .selected_text(tl!(kind_name(kind)))
        .show_ui(ui, |ui| {
            for option in [Kind::Auto, Kind::None, Kind::Solid] {
                ui.selectable_value(&mut kind, option, tl!(kind_name(option)));
            }
        });
    if kind != fill.kind() {
        edit(app, id, part, kind_edit(kind));
    }
    if let Fill::Solid { color, transparency } = fill {
        let mut picked = color;
        if ui.color_edit_button_srgb(&mut picked).changed() {
            edit(app, id, part, color_edit(picked));
        }
        let mut alpha = transparency.clamp(0.0, 100.0);
        if ui.add(Slider::new(&mut alpha, 0.0..=100.0).text(tl!("Transparency:"))).changed() {
            edit(app, id, part, transparency_edit(alpha));
        }
    }
}

fn slider(ui: &mut Ui, label: &'static str, value: f32, range: std::ops::RangeInclusive<f32>) -> Option<f32> {
    let mut value = if value.is_finite() { value.clamp(*range.start(), *range.end()) } else { *range.start() };
    ui.add(Slider::new(&mut value, range).text(tl!(label))).changed().then_some(value)
}

fn border_controls(app: &mut SlideApp, ui: &mut Ui, id: deckcraft_model::ShapeId, part: Part, format: Format) {
    ui.separator();
    ui.label(tl!("Border"));
    let mut kind = format.border.kind();
    ComboBox::from_id_salt(("chart-format-border-kind", id.0, deckcraft_chart_format::part_id(part)))
        .selected_text(tl!(match kind { Kind::Auto => "Automatic", Kind::None => "No line", Kind::Solid => "Solid" }))
        .show_ui(ui, |ui| {
            for option in [Kind::Auto, Kind::None, Kind::Solid] {
                let label = match option { Kind::Auto => "Automatic", Kind::None => "No line", Kind::Solid => "Solid" };
                ui.selectable_value(&mut kind, option, tl!(label));
            }
        });
    if kind != format.border.kind() {
        edit(app, id, part, Edit::Border(kind));
    }
    if let Border::Solid(line) = format.border {
        let mut color = line.color;
        if ui.color_edit_button_srgb(&mut color).changed() {
            edit(app, id, part, Edit::BorderColor(color));
        }
        if let Some(value) = slider(ui, "Width:", line.width, 0.0..=20.0) {
            edit(app, id, part, Edit::BorderWidth(value));
        }
        if let Some(value) = slider(ui, "Transparency:", line.transparency, 0.0..=100.0) {
            edit(app, id, part, Edit::BorderTransparency(value));
        }
        let mut compound = line.compound;
        ComboBox::from_id_salt(("chart-format-compound-value", id.0, deckcraft_chart_format::part_id(part)))
            .selected_text(tl!(compound.name()))
            .show_ui(ui, |ui| {
                for option in Compound::ALL {
                    ui.selectable_value(&mut compound, option, tl!(option.name()));
                }
            });
        if compound != line.compound {
            edit(app, id, part, Edit::Compound(compound));
        }
        let mut dash = line.dash;
        ComboBox::from_id_salt(("chart-format-dash", id.0, deckcraft_chart_format::part_id(part)))
            .selected_text(tl!(dash.name()))
            .show_ui(ui, |ui| {
                for option in Dash::ALL {
                    ui.selectable_value(&mut dash, option, tl!(option.name()));
                }
            });
        if dash != line.dash {
            edit(app, id, part, Edit::Dash(dash));
        }
    }
}

fn effects_controls(app: &mut SlideApp, ui: &mut Ui, id: deckcraft_model::ShapeId, part: Part, format: Format) {
    ui.separator();
    ui.label(tl!("Effects"));
    let mut shadow = format.shadow.is_some();
    if ui.checkbox(&mut shadow, tl!("Shadow")).changed() {
        edit(app, id, part, Edit::Shadow(shadow));
    }
    if let Some(current) = format.shadow {
        let mut color = current.color;
        if ui.color_edit_button_srgb(&mut color).changed() {
            edit(app, id, part, Edit::ShadowColor(color));
        }
        for (label, value, range, change) in [
            ("Blur:", current.blur, 0.0..=100.0, Edit::ShadowBlur as fn(f32) -> Edit),
            ("Angle:", current.angle, 0.0..=359.9, Edit::ShadowAngle),
            ("Distance:", current.distance, 0.0..=200.0, Edit::ShadowDistance),
            ("Transparency:", current.transparency, 0.0..=100.0, Edit::ShadowTransparency),
        ] {
            if let Some(value) = slider(ui, label, value, range) {
                edit(app, id, part, change(value));
            }
        }
    }
    let mut glow = format.glow.is_some();
    if ui.checkbox(&mut glow, tl!("Glow")).changed() {
        edit(app, id, part, Edit::GlowSize(if glow { format.glow.map_or(5.0, |g| g.size) } else { 0.0 }));
    }
    if let Some(current) = format.glow {
        let mut color = current.color;
        if ui.color_edit_button_srgb(&mut color).changed() {
            edit(app, id, part, Edit::GlowColor(color));
        }
        if let Some(value) = slider(ui, "Size:", current.size, 0.0..=150.0) {
            edit(app, id, part, Edit::GlowSize(value));
        }
        if let Some(value) = slider(ui, "Transparency:", current.transparency, 0.0..=100.0) {
            edit(app, id, part, Edit::GlowTransparency(value));
        }
    }
    if let Some(value) = slider(ui, "Soft Edges", format.soft_edge, 0.0..=100.0) {
        edit(app, id, part, Edit::SoftEdge(value));
    }
}

fn text_controls(app: &mut SlideApp, ui: &mut Ui, id: deckcraft_model::ShapeId, part: Part, format: Format) {
    ui.separator();
    ui.label(tl!("Text"));
    fill_controls(
        app,
        ui,
        id,
        part,
        format.text.fill,
        "Text Fill",
        Edit::TextFill,
        Edit::TextColor,
        Edit::TextTransparency,
    );
    let mut outline = format.text.outline.is_some();
    if ui.checkbox(&mut outline, tl!("Text Outline")).changed() {
        edit(app, id, part, Edit::TextOutline(outline));
    }
    if let Some(current) = format.text.outline {
        let mut color = current.color;
        if ui.color_edit_button_srgb(&mut color).changed() {
            edit(app, id, part, Edit::TextOutlineColor(color));
        }
        if let Some(value) = slider(ui, "Width:", current.width, 0.0..=20.0) {
            edit(app, id, part, Edit::TextOutlineWidth(value));
        }
    }
    let size = format.text.size.unwrap_or(14.0);
    if let Some(value) = slider(ui, "Font size:", size, 1.0..=400.0) {
        edit(app, id, part, Edit::FontSize(Some(value)));
    }
    if format.text.size.is_some() && ui.button(tl!("Automatic")).clicked() {
        edit(app, id, part, Edit::FontSize(None));
    }
}

pub(crate) fn show(app: &mut SlideApp, ui: &mut Ui) {
    let Some((id, chart)) = selected(app) else {
        ui.label(tl!("Select a chart to format it."));
        return;
    };
    let parts = chart_parts(&chart);
    let key = egui::Id::new(("ppt4me-chart-format-part", id.0));
    let saved = ui.ctx().data(|data| data.get_temp::<String>(key)).unwrap_or_else(|| String::from("chartArea"));
    let part = deckcraft_chart_format::part_from_id(&saved)
        .filter(|part| parts.iter().any(|(candidate, _)| candidate == part))
        .unwrap_or(Part::ChartArea);
    let label = parts.iter().find(|(candidate, _)| *candidate == part).map_or(tl!("Chart Area"), |(_, label)| label.as_str());
    let mut selected = part;
    ComboBox::from_id_salt(("ppt4me-chart-format-part-picker", id.0))
        .selected_text(label)
        .show_ui(ui, |ui| {
            for (candidate, name) in &parts {
                ui.selectable_value(&mut selected, *candidate, name);
            }
        });
    if selected != part {
        ui.ctx().data_mut(|data| data.insert_temp(key, deckcraft_chart_format::part_id(selected)));
    }
    let format = chart.format.get(selected);
    if selected == Part::ChartArea {
        let mut rounded = chart.format.rounded_corners;
        if ui.checkbox(&mut rounded, tl!("Rounded corners")).changed() {
            edit(app, id, selected, Edit::RoundedCorners(rounded));
        }
    }
    if selected.has_fill() {
        fill_controls(app, ui, id, selected, format.fill, "Fill", Edit::Fill, Edit::FillColor, Edit::FillTransparency);
    }
    border_controls(app, ui, id, selected, format);
    if selected.has_effects() {
        effects_controls(app, ui, id, selected, format);
    }
    if selected.has_text() {
        text_controls(app, ui, id, selected, format);
    }
    ui.separator();
    if ui.button(tl!("Reset to Automatic")).clicked() {
        edit(app, id, selected, Edit::Reset);
    }
}
