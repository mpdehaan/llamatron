// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs a scene's page and a clip's page share: how loud it plays and its ramps, its shapes, the draws it resets and its other generators.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::file_format::{
    DrawSetting, DRAW_NAMES, GENERATOR_ENABLED, PLACED_SHAPES, RAMP_WAYS, VELOCITY_RAMP_SETTINGS,
};
use llamatron_model::schema::tables::limits::MIN_RAMP_BARS;
use llamatron_model::schema::tables::limits::{
    MAX_RAMP_BARS, MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT,
};
use llamatron_model::schema::tables::plugins::PLUGINS;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::{labels, legends, marks, messages, named};

use crate::forms::nodes::{Edit, Field, NumberField};
use crate::pages::arrange::holder::Holder;
use crate::pages::generators::generator_home::GeneratorHome;
use crate::pages::generators::generator_list_page::GeneratorListPage;
use crate::pages::generators::generators_page::label_of;
use crate::pages::generators::octave_edit::{edit_octave, octave_end};
use crate::pages::generators::plugin_editor::{open_row_editor, view_write, Made};
use crate::pages::list_page::ListPage;
use crate::pages::set::grooves_page::groove_names;
use crate::settings::named_in;
use crate::tables::generator_views::SettingView;
use crate::ui::app::App;
use crate::widgets::controls::from_above::{Above, FromAbove};
use crate::widgets::panels::tab_box::{columns_of_sections, Tab, TabColumn};

/// The place of a ramp's length, Over, among its start, end and length.
const OVER_PLACE: usize = 2;

/// A velocity as written, which a level or a ramp leaves alone.
pub const AS_WRITTEN: i64 = 100;

/// Where each tab's fields take their ids from, so that no two tabs' fields share one.
pub const VELOCITY_IDS: usize = 100;
pub const TEMPO_RAMP_IDS: usize = 200;
pub const SHAPE_IDS: usize = 300;
pub const RESET_IDS: usize = 400;
pub const GENERATORS: usize = 500;

/// A percentage as a field shows it.
pub fn percent_shown(percent: i64) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// The bars a ramp takes as its field shows them.
pub fn bars_shown(bars: i64) -> String {
    if bars == MIN_RAMP_BARS {
        marks::MSG_RAMP_ONE_BAR_SHOWN.to_string()
    } else {
        named(marks::MSG_RAMP_BARS_SHOWN, &[(fill::BARS, bars.into())])
    }
}

/// What a table keyed by a ramp's way and part holds for one, such as velocity_in_start.
pub fn labeled(
    table: &'static [(&'static [&'static str], &'static str)],
    way: &str,
    part: &str,
) -> &'static str {
    table
        .iter()
        .find(|(key, _)| key[0] == way && key[1] == part)
        .map_or("", |(_, label)| label)
}

fn velocity_ramp_setting(way: &str, part: &str) -> &'static str {
    labeled(VELOCITY_RAMP_SETTINGS, way, part)
}

/// The Velocity tab: the level across the top, then a column for each ramp; own reads the page's own setting and above the
/// scene's, for a clip that takes it from there.
pub fn velocity_tab(own: &dyn Fn(&str) -> Option<i64>, above: &dyn Fn(&str) -> Option<i64>) -> Tab {
    let level = own(file_format::TrackSetting::VELOCITY);
    let level_field = Field::number(NumberField {
        id: VELOCITY_IDS,
        label: labels::MSG_VELOCITY_PERCENT_LABEL,
        number: level,
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: AS_WRITTEN,
        shown: Some(percent_shown(level.unwrap_or(AS_WRITTEN))),
    })
    .with_clear(&percent_shown(AS_WRITTEN))
    .writing(file_format::TrackSetting::VELOCITY);
    let mut fields = Vec::new();
    let mut id = VELOCITY_IDS;
    let read = RampReading { own, above };
    for way in RAMP_WAYS {
        let names: Vec<&str> = [
            file_format::RampPart::START,
            file_format::RampPart::END,
            file_format::RampPart::OVER,
        ]
        .iter()
        .map(|part| velocity_ramp_setting(way, part))
        .collect();
        id += 1;
        let is_set = names.iter().any(|name| own(name).is_some());
        let heading = named_in(labels::MSG_RAMP_HEADINGS, way);
        fields.push(Field::heading(id, &heading, is_set));
        for (part, name) in [file_format::RampPart::START, file_format::RampPart::END]
            .iter()
            .zip(&names)
        {
            id += 1;
            fields.push(ramp_end_field(id, (way, part), name, &read));
        }
        id += 1;
        fields.push(ramp_over_field(id, way, names[OVER_PLACE], &read));
    }
    let mut tab = Tab::new(labels::MSG_VELOCITY_TAB, columns_of_sections(fields));
    tab.top = vec![level_field];
    tab
}

/// How a ramp's settings are read: the page's own value of a setting, and the one it takes from above where it has
/// none.
struct RampReading<'a> {
    own: &'a dyn Fn(&str) -> Option<i64>,
    above: &'a dyn Fn(&str) -> Option<i64>,
}

/// A velocity ramp's start or end: a percent of its own, the scene's where a clip takes it from there, or as written.
fn ramp_end_field(
    id: usize,
    (way, part): (&str, &str),
    name: &str,
    read: &RampReading<'_>,
) -> Field {
    let RampReading { own, above } = *read;
    let taken = above(name);
    let shown = match (own(name), taken) {
        (Some(value), _) => percent_shown(value),
        (None, Some(value)) => FromAbove {
            value: &percent_shown(value),
            above: Above::Scene,
        }
        .shown(),
        (None, None) => percent_shown(AS_WRITTEN),
    };
    let cleared = if taken.is_some() {
        legends::MSG_FROM_SCENE_WHAT.to_string()
    } else {
        percent_shown(AS_WRITTEN)
    };
    Field::number(NumberField {
        id,
        label: labeled(labels::MSG_VELOCITY_RAMP_LABELS, way, part),
        number: own(name),
        lowest: Some(MIN_VELOCITY_PERCENT),
        highest: Some(MAX_VELOCITY_PERCENT),
        start: taken.unwrap_or(AS_WRITTEN),
        shown: Some(shown),
    })
    .with_clear(&cleared)
    .with_shown_label(&named_in(labels::MSG_RAMP_PART_LABELS, part))
    .writing(name)
}

/// How many bars a velocity ramp takes: its own, the scene's where a clip takes it from there, or none.
fn ramp_over_field(id: usize, way: &str, over: &str, read: &RampReading<'_>) -> Field {
    let RampReading { own, above } = *read;
    let taken = above(over);
    let shown = match (own(over), taken) {
        (Some(bars), _) => bars_shown(bars),
        (None, Some(bars)) => FromAbove {
            value: &bars_shown(bars),
            above: Above::Scene,
        }
        .shown(),
        (None, None) => marks::MSG_NONE_SHOWN.to_string(),
    };
    let cleared = if taken.is_some() {
        legends::MSG_FROM_SCENE_WHAT
    } else {
        marks::MSG_NONE_SHOWN
    };
    Field::number(NumberField {
        id,
        label: labeled(
            labels::MSG_VELOCITY_RAMP_LABELS,
            way,
            file_format::RampPart::OVER,
        ),
        number: own(over),
        lowest: Some(MIN_RAMP_BARS),
        highest: Some(MAX_RAMP_BARS),
        start: taken.unwrap_or(MIN_RAMP_BARS),
        shown: Some(shown),
    })
    .with_clear(cleared)
    .with_shown_label(&named_in(
        labels::MSG_RAMP_PART_LABELS,
        file_format::RampPart::OVER,
    ))
    .writing(over)
}

/// The Shapes tab: a column for each shape a scene or a clip places on its notes.
pub fn shapes_tab(app: &App, data: &Data) -> Tab {
    let mut made = Made::over(app, data).counting_from(SHAPE_IDS);
    let mut fields = Vec::new();
    for shape in PLACED_SHAPES {
        fields.extend(made.shape_section(shape));
    }
    Tab::new(labels::MSG_SHAPES_TAB, columns_of_sections(fields))
}

/// The draws of a song that hold a value in a slot, in order.
pub fn draws_with_values(song: &Song) -> Vec<&'static str> {
    DRAW_NAMES
        .iter()
        .copied()
        .filter(|name| {
            song.draws().iter().any(|(found, draw)| {
                found == name
                    && draw
                        .get_written(DrawSetting::SLOTS)
                        .and_then(Data::as_list)
                        .is_some_and(|slots| slots.iter().any(|slot| !slot.is_null()))
            })
        })
        .collect()
}

/// The Reset Draws tab: a toggle for each draw that holds a value, on where the scene or clip resets it as it starts,
/// pressing it switching that draw's reset.
pub fn reset_draws_tab(song: &Song, holder: &Holder) -> Tab {
    let setting = holder.reset_setting();
    let reset = setting.and_then(|setting| holder.written(song, setting).cloned());
    let resets: Vec<&str> = reset
        .as_ref()
        .and_then(Data::as_list)
        .map_or(Vec::new(), |names| {
            names.iter().filter_map(Data::as_str).collect()
        });
    let names = draws_with_values(song);
    let mut toggles = Vec::new();
    for (place, name) in names.iter().enumerate() {
        let on = resets.contains(name);
        let toggle = ResetToggle {
            holder: holder.clone(),
            setting,
            reset: reset.clone(),
            draw: name,
            on,
        };
        let label = named(labels::MSG_RESET_LABEL, &[(fill::NAME, (*name).into())]);
        toggles.push(
            Field::toggle(RESET_IDS + place, &label, on).on_press(move |app| toggle.press(app)),
        );
    }
    let mut tab = Tab::new(
        labels::MSG_RESET_DRAWS_TAB,
        vec![TabColumn::new(None, toggles)],
    );
    if names.is_empty() {
        tab.remarks = vec![labels::MSG_NO_DRAWS_CONFIGURED.to_string()];
    }
    tab
}

/// One draw's toggle on the Reset Draws tab: what holds the resets, the setting they are written in, the draws reset
/// now, the draw, and whether it is reset.
struct ResetToggle {
    holder: Holder,
    setting: Option<&'static str>,
    reset: Option<Data>,
    draw: &'static str,
    on: bool,
}

impl ResetToggle {
    /// The draw's reset switched.
    fn press(&self, app: &mut App) {
        if let Some(setting) = self.setting {
            let value = resets_after(self.reset.as_ref(), self.draw, !self.on);
            self.holder.write(app, setting, value);
        }
    }
}

/// The tab of other generators: one field listing each, its kind before its name, ENTER opening the list of them.
pub fn generators_tab(app: &App, holder: &Holder, opener_crumbs: Vec<String>) -> Tab {
    let setlist = app.document.get_setlist();
    let chains = holder.written(app.document.song(), holder.chains_setting());
    let listed: Vec<String> = chain_names(chains)
        .iter()
        .map(|name| listed_generator(setlist, name))
        .collect();
    let shown = if listed.is_empty() {
        marks::MSG_NONE_SHOWN.to_string()
    } else {
        listed.join(messages::MSG_LIST_JOIN)
    };
    let opened = holder.clone();
    let cleared = holder.clone();
    let field = Field::custom(GENERATORS, labels::MSG_GENERATORS_FIELD_LABEL, &shown)
        .with_enter(legends::What::EDIT)
        .with_clear(marks::MSG_NONE_SHOWN)
        .on_open(move |app| open_generators(app, &opened, &opener_crumbs))
        .on_clear(move |app| cleared.write(app, cleared.chains_setting(), None));
    Tab::new(
        labels::MSG_USER_TAB,
        vec![TabColumn::new(None, vec![field])],
    )
}

/// The list of what a holder's generators are, opened from its page.
fn open_generators(app: &mut App, holder: &Holder, opener_crumbs: &[String]) {
    let page = GeneratorListPage {
        holder: holder.clone(),
        opener_crumbs: opener_crumbs.to_vec(),
    };
    app.show_page(Box::new(ListPage::new(page)));
}

/// A generator of a list as a page shows it, its kind before its name, as Chain (fills).
pub fn listed_generator(
    setlist: &llamatron_model::objects::setlist::Setlist,
    name: &str,
) -> String {
    let kind = PLUGINS
        .iter()
        .find(|plugin| setlist.get_item(plugin.section, name).is_some())
        .map_or(labels::MSG_CHAIN_LABEL, |plugin| label_of(plugin.name));
    named(
        labels::MSG_LISTED_GENERATOR,
        &[(fill::KIND, kind.into()), (fill::NAME, name.into())],
    )
}

/// The names a list of generators holds, as written.
pub fn chain_names(chains: Option<&Data>) -> Vec<String> {
    chains.and_then(Data::as_list).map_or(Vec::new(), |names| {
        names
            .iter()
            .filter_map(|name| name.as_str().map(str::to_string))
            .collect()
    })
}

/// Whether a built-in generator's data says it is switched on, which it is not until enabled.
pub fn built_in_on(data: Option<&Data>) -> bool {
    data.and_then(|settings| settings.get(GENERATOR_ENABLED))
        .is_some_and(|value| value.is_true())
}

/// A tab of a generator built into a track or a clip, made from its plugin's view, its fields' ids counting from first_id;
/// None for a kind no view describes.
pub fn built_in_tab(
    app: &App,
    built_ins: Option<&Data>,
    kind: &'static str,
    first_id: usize,
) -> Option<Tab> {
    let empty = Data::Map(Vec::new());
    let data = built_ins
        .and_then(|built_ins| built_ins.get(kind))
        .unwrap_or(&empty);
    let mut made = Made::of(app, kind, data, true)?.counting_from(first_id);
    Some(made.tab(&tab_label_of(kind)))
}

/// The setting an edit of a built-in generator's tab writes and its value, None leaving it out of the file: its Enabled
/// toggle, which a built-in generator writes only while on, or a field its plugin's view shows.
pub fn built_in_edit(
    app: &App,
    built_ins: Option<&Data>,
    spot: BuiltInSpot,
    edit: &Edit,
) -> Option<(&'static str, Option<Data>)> {
    if spot.id == spot.first_id + 1 {
        return match edit {
            Edit::Toggle(on) => Some((GENERATOR_ENABLED, on.then_some(Data::Bool(true)))),
            _ => None,
        };
    }
    let (view, mode) = built_in_view(app, built_ins, spot)?;
    view_write(view, edit, mode.as_deref())
}

/// Where a field of a built-in generator's tab is: the generator's kind, the first id of its tab's fields, and the
/// field's own id.
#[derive(Clone, Copy)]
pub struct BuiltInSpot {
    kind: &'static str,
    first_id: usize,
    id: usize,
}

impl BuiltInSpot {
    /// The spot of a field on a track's or a clip's page, by its id; none where the id is no built-in generator's.
    pub fn of(id: usize) -> Option<BuiltInSpot> {
        let place = id / BUILT_IN_IDS;
        let kind = built_in_kinds().get(place.checked_sub(1)?).copied()?;
        Some(BuiltInSpot {
            kind,
            first_id: BUILT_IN_IDS * place,
            id,
        })
    }
}

/// Every field a built-in generator's tab shows, by its id, with the generator's mode where it has one.
struct BuiltInViews {
    views: Vec<(usize, &'static SettingView)>,
    mode: Option<String>,
}

/// Every field a built-in generator's tab shows, its ids counted from the tab's first.
fn built_in_views(app: &App, built_ins: Option<&Data>, spot: BuiltInSpot) -> Option<BuiltInViews> {
    let empty = Data::Map(Vec::new());
    let data = built_ins
        .and_then(|built_ins| built_ins.get(spot.kind))
        .unwrap_or(&empty);
    let built_in = true;
    let mut made = Made::of(app, spot.kind, data, built_in)?.counting_from(spot.first_id);
    let _ = made.tab(&tab_label_of(spot.kind));
    Some(BuiltInViews {
        views: made.views().to_vec(),
        mode: made.mode(),
    })
}

/// What a built-in generator's field shows, by its id, with the generator's mode where it has one.
fn built_in_view(
    app: &App,
    built_ins: Option<&Data>,
    spot: BuiltInSpot,
) -> Option<(&'static SettingView, Option<String>)> {
    let BuiltInViews { views, mode } = built_in_views(app, built_ins, spot)?;
    let view = views_view(&views, spot.id)?;
    Some((view, mode))
}

/// The view of a field among a tab's, by its id.
fn views_view(views: &[(usize, &'static SettingView)], id: usize) -> Option<&'static SettingView> {
    views
        .iter()
        .find(|(found, _)| *found == id)
        .map(|(_, view)| *view)
}

/// A field of a track's or a clip's built-in generator: what holds the generator, the field's id, and the crumbs of the
/// page it is on.
pub struct BuiltInField {
    pub holder: Holder,
    pub id: usize,
    pub opener_crumbs: Vec<String>,
}

/// Do an edit of a built-in generator's field that more than a write answers, over the track's or the clip's own
/// generator, saying whether the edit was one: an end of a range of octaves, asked for with ENTER, typed or stepped; or
/// ENTER on a field that opens a row editor, its offsets, a row of its steps or its guitar bar.
pub fn edit_built_in(
    app: &mut App,
    built_ins: Option<&Data>,
    field: BuiltInField,
    edit: &Edit,
) -> bool {
    let Some(spot) = BuiltInSpot::of(field.id) else {
        return false;
    };
    let Some(BuiltInViews { views, .. }) = built_in_views(app, built_ins, spot) else {
        return false;
    };
    let Some(view) = views_view(&views, spot.id) else {
        return false;
    };
    let kind = spot.kind;
    let home = GeneratorHome::BuiltIn {
        holder: field.holder,
        kind,
        opener_crumbs: field.opener_crumbs,
    };
    if let Some(end) = octave_end(kind, &views, view) {
        return edit_octave(app, &home, &end, edit);
    }
    *edit == Edit::Enter && open_row_editor(app, view, kind, home)
}

/// How many ids each built-in generator's tab's fields have to themselves on a track's or a clip's page, past the
/// shared tabs' own.
pub const BUILT_IN_IDS: usize = 1000;

/// Whether a field's id on a track's or a clip's page is a built-in generator's.
pub fn is_built_in(id: usize) -> bool {
    (BUILT_IN_IDS..BUILT_IN_IDS * (built_in_kinds().len() + 1)).contains(&id)
}

/// A track's or a clip's built-in generators after a key edited one of their fields, by the field's id: the value to write
/// for them, None taking them out of the file, or None where the field writes nothing so.
pub fn built_ins_after(
    app: &App,
    built_ins: Option<&Data>,
    id: usize,
    edit: &Edit,
) -> Option<Option<Data>> {
    let spot = BuiltInSpot::of(id)?;
    let (setting, value) = built_in_edit(app, built_ins, spot, edit)?;
    Some(with_built_in(built_ins, spot.kind, setting, value))
}

/// A track's or a clip's built-in generators with one setting of one kind written, or taken out with None; None where none
/// is left.
pub fn with_built_in(
    built_ins: Option<&Data>,
    kind: &str,
    setting: &str,
    value: Option<Data>,
) -> Option<Data> {
    let mut kinds: Vec<(Data, Data)> = built_ins
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    let mut settings: Vec<(Data, Data)> = kinds
        .iter()
        .find(|(found, _)| found.as_str() == Some(kind))
        .and_then(|(_, settings)| settings.as_map().map(<[(Data, Data)]>::to_vec))
        .unwrap_or_default();
    settings.retain(|(found, _)| found.as_str() != Some(setting));
    if let Some(value) = value {
        settings.push((Data::text(setting), value));
    }
    match kinds
        .iter_mut()
        .find(|(found, _)| found.as_str() == Some(kind))
    {
        Some((_, held)) => *held = Data::Map(settings.clone()),
        None => kinds.push((Data::text(kind), Data::Map(settings.clone()))),
    }
    kinds.retain(|(_, held)| held.as_map().is_some_and(|pairs| !pairs.is_empty()));
    (!kinds.is_empty()).then_some(Data::Map(kinds))
}

/// A built-in generator's tab's label.
pub fn tab_label_of(kind: &str) -> String {
    use llamatron_strings::plugin_texts::{arp, chords, guitarify, phrasing, timing};
    match kind {
        words::CHORDS => chords::MSG_TAB_LABEL,
        words::ARP => arp::MSG_TAB_LABEL,
        words::GUITARIFY => guitarify::MSG_TAB_LABEL,
        words::TIMING => timing::MSG_TAB_LABEL,
        _ => phrasing::MSG_TAB_LABEL,
    }
    .to_string()
}

/// The kinds built into a track or a clip, in the order their tabs stand.
pub fn built_in_kinds() -> Vec<&'static str> {
    let mut kinds: Vec<(i64, &'static str)> = PLUGINS
        .iter()
        .filter_map(|plugin| plugin.built_in_place.map(|place| (place, plugin.name)))
        .collect();
    kinds.sort();
    kinds.into_iter().map(|(_, name)| name).collect()
}

/// Change the current song, as one edit of the set.
pub fn write_in_song(app: &mut App, change: impl FnOnce(&mut Song)) {
    let name = app.document.get_current_song_name().to_string();
    app.document.change_set(|setlist| {
        if let Some(song) = setlist.get_song_mut(&name) {
            change(song);
        }
    });
}

/// The field of an id among a page's nodes, a cell of a row among them.
pub fn field_of(nodes: &[crate::pages::field_page::Node], id: usize) -> Option<Field> {
    use crate::pages::field_page::Node;
    nodes.iter().find_map(|node| match node {
        Node::Field(field) => field.find(id).cloned(),
        Node::TabBox(tab_box) => tab_box.tabs.iter().find_map(|tab| {
            tab.every_field()
                .into_iter()
                .find_map(|field| field.find(id).cloned())
        }),
    })
}

/// The answer a picker gives for its first choice, the value taken from above or none.
pub const FROM_ABOVE: &str = "";
/// The answer a groove picker gives for playing straight, which no groove's name can be.
const GROOVE_OFF: &str = "\0off";

/// Ask the page's picker for one of a list, opening on the current answer: the options as shown, the answers they give.
pub fn ask_choice(
    app: &mut App,
    title: &str,
    options: Vec<String>,
    choices: Vec<String>,
    current: &str,
) {
    let place = choices
        .iter()
        .position(|choice| choice == current)
        .unwrap_or(0);
    app.asking = Some(Edit::AskChoice {
        title: title.to_string(),
        options,
        current: place,
        choices,
    });
}

/// Ask for a value taken from above, shown first as `above`, or one of a list of names, opening on the current one.
pub fn ask_name_or_above(
    app: &mut App,
    title: &str,
    above: &str,
    names: Vec<String>,
    current: Option<&str>,
) {
    let mut options = vec![above.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![FROM_ABOVE.to_string()];
    choices.extend(names);
    ask_choice(app, title, options, choices, current.unwrap_or(FROM_ABOVE));
}

/// Ask for a name among some, with nothing from above to take: a track's instrument, which is changed but never taken
/// away.
pub fn ask_name(app: &mut App, title: &str, names: Vec<String>, current: Option<&str>) {
    let first = names.first().cloned().unwrap_or_default();
    ask_choice(app, title, names.clone(), names, current.unwrap_or(&first));
}

/// The value a picker's answer stores: the name chosen, or None for the first choice.
pub fn chosen_name(chosen: &str) -> Option<Data> {
    (chosen != FROM_ABOVE).then(|| Data::text(chosen))
}

/// Ask for a scene's or a track's groove: from above, off, or a groove by name, opening on the current choice.
pub fn ask_groove(app: &mut App, title: &str, above: &str, current: Option<&Data>) {
    let names = crate::settings::sorted_names(&groove_names(app));
    let mut options = vec![above.to_string(), labels::MSG_GROOVE_OFF_OPTION.to_string()];
    options.extend(names.iter().cloned());
    let mut choices = vec![FROM_ABOVE.to_string(), GROOVE_OFF.to_string()];
    choices.extend(names);
    let current = match current {
        Some(Data::Bool(false)) => GROOVE_OFF,
        Some(Data::Text(name)) => name.as_str(),
        _ => FROM_ABOVE,
    };
    ask_choice(app, title, options, choices, current);
}

/// The groove choice a groove picker's answer stores: None from above, false off, or the groove's name.
pub fn groove_answer(chosen: &str) -> Option<Data> {
    match chosen {
        FROM_ABOVE => None,
        GROOVE_OFF => Some(Data::Bool(false)),
        name => Some(Data::text(name)),
    }
}

/// A groove choice a step along: from above first, then off, then each groove by name, stopping at both ends.
pub fn groove_choice_after(app: &App, current: Option<&Data>, offset: i64) -> Option<Data> {
    let names = crate::settings::sorted_names(&groove_names(app));
    let mut choices = vec![None, Some(Data::Bool(false))];
    choices.extend(names.into_iter().map(|name| Some(Data::Text(name))));
    let current = current.filter(|value| !value.is_null()).cloned();
    let place = choices
        .iter()
        .position(|choice| *choice == current)
        .unwrap_or(0) as i64;
    choices[(place + offset).clamp(0, choices.len() as i64 - 1) as usize].clone()
}

/// The draws a scene or a clip resets with one switched on or off, in the draws' order, or None where it resets none.
pub fn resets_after(reset: Option<&Data>, draw: &str, on: bool) -> Option<Data> {
    let mut names: Vec<String> = reset.and_then(Data::as_list).map_or(Vec::new(), |names| {
        names
            .iter()
            .filter_map(Data::as_str)
            .map(str::to_string)
            .collect()
    });
    names.retain(|name| name != draw);
    if on {
        names.push(draw.to_string());
    }
    let ordered: Vec<Data> = DRAW_NAMES
        .iter()
        .filter(|name| names.iter().any(|each| each == *name))
        .map(|name| Data::text(name))
        .collect();
    (!ordered.is_empty()).then_some(Data::List(ordered))
}

/// The set's scales by name, sorted.
pub fn scale_names(app: &App) -> Vec<String> {
    let names: Vec<String> = app
        .document
        .get_setlist()
        .items(file_format::Section::SCALES)
        .iter()
        .map(|(name, _)| name.clone())
        .collect();
    crate::settings::sorted_names(&names)
}
