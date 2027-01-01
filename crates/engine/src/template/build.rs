//! Build an original template from its variant's pages and stencils. The same VSTX writer
//! and reader build its package and the model used by a new drawing. The new drawing keeps
//! the model and can release the package bytes.

use diacraft_doc::{Cell, CellAddr, Document, RuleSet, SheetRef, Value, WindowFlags};
use diacraft_vsdx::{Kind, Limits, Variant, WriteOptions, read, write_with};

use super::catalogue::{
    Measure, ORG_CHART_SEED, POOL_LEFT, POOL_SEED, POOL_WIDTH, PageSpec, Seed, Start, TemplateSpec, bpmn_shift, is_bpmn, scale_cell,
};
use super::names::store_ids;
use crate::draw::container::Dir;
use crate::draw::container::swimlane::{self, Create};
use crate::draw::container::swimlane_pool;
use crate::draw::paper::size_preset;
use crate::draw::{self, SizeChoice};
use crate::error::{Result, failed, internal};
use crate::stencil::swimlane::{LANE_LABEL, PHASE_LABEL};
use crate::stencil::{Units, store};
use crate::theme::{self, Choice};
use crate::validate::rule_sets;

/// The bottom edge and the height of the pool a blank BPMN drawing starts with, in inches on a US Letter page. It is at the top of the page, since a lane
/// added after the last one makes the pool grow downward.
const BLANK_POOL: (f64, f64) = (5.6, 2.0);

/// A template made: the package, the document it reads as, and what the writer said.
pub struct Built {
    /// The `.vstx` package (a new drawing made from the template does not keep it).
    pub bytes: Vec<u8>,
    /// The document those bytes read as: the new drawing's model.
    pub document: Document,
    /// What was odd about the write, in words. Empty for a template of ours.
    pub warnings: Vec<String>,
}

/// Makes `spec` into a document and the bytes of a `.vstx`. `cmd` names the command in an error.
pub fn build(cmd: &str, spec: &TemplateSpec) -> Result<Built> {
    build_variant(cmd, spec, spec.default_start())
}

/// Make the same file package as the default entry point, with the selected variant.
pub fn build_variant(cmd: &str, spec: &TemplateSpec, start: &Start) -> Result<Built> {
    package(cmd, spec, start, Some(true))
}

/// [`build_variant`] for a person's new drawing: the shapes its seed drops take the page's theme, or with `follow` off keep their own look, as every new shape does. The
/// built-in template files themselves (`build_variant`) hold the seed as a drawing made with the setting on does, so that a start from the file is a start from the template's name.
pub(crate) fn build_following(cmd: &str, spec: &TemplateSpec, start: &Start, follow: bool) -> Result<Built> {
    package(cmd, spec, start, Some(follow))
}

fn package(cmd: &str, spec: &TemplateSpec, start: &Start, follow: Option<bool>) -> Result<Built> {
    let mut notes = Vec::new();
    let doc = document_noting(cmd, spec, start, follow, &mut notes)?;
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Template, macro_enabled: false }), ..WriteOptions::default() };
    let written = write_with(&doc, None, &options).map_err(|e| failed(cmd, crate::shown(&format!("the template could not be written: {e}"), 300)))?;
    let (document, report) = read(&written.bytes, &Limits::default())
        .map_err(|e| internal(cmd, crate::shown(&format!("the template could not be read back: {e}"), 300)))?;
    let mut warnings = notes;
    warnings.extend(written.warnings);
    warnings.extend(report.warnings);
    Ok(Built { bytes: written.bytes, document, warnings })
}

/// Build a fresh model before touching the current session or its open stencils.
pub(crate) fn document(cmd: &str, spec: &TemplateSpec, start: &Start) -> Result<Document> {
    document_noting(cmd, spec, start, None, &mut Vec::new())
}

/// [`document`], putting in `notes` what the drawing's warnings say of it: a shape of the seed left out because the file of its stencil could not be had.
fn document_noting(cmd: &str, spec: &TemplateSpec, start: &Start, follow: Option<bool>, notes: &mut Vec<String>) -> Result<Document> {
    let mut doc = crate::snap::blank_drawing();
    let first = doc.pages.iter().next().map(|p| p.id).ok_or_else(|| internal(cmd, "a new document without a page"))?;
    let wrong = |e: draw::Problem| e.into_engine(cmd);
    // The original C4 template has no reference counterpart; retain the cells its own setup wrote.
    if spec.id == "c4_diagram" {
        let size = size_preset("letter").ok_or_else(|| internal(cmd, "US Letter is missing"))?;
        draw::set_size(&mut doc, first, SizeChoice::Preset(size)).map_err(wrong)?;
        draw::set_orientation(&mut doc, first, crate::draw::paper::Orientation::Landscape).map_err(wrong)?;
    } else {
        for (index, page) in start.pages().enumerate() {
            let id = if index == 0 {
                doc.rename_page(first, page.name).map_err(|e| internal(cmd, e.to_string()))?;
                first
            } else {
                doc.add_page(Some(page.name)).map_err(|e| internal(cmd, e.to_string()))?
            };
            configure_page(&mut doc, id, page, start.units).map_err(wrong)?;
        }
        crate::view::set(&mut doc, &WindowFlags { grid: Some(start.grid), ..Default::default() }).map_err(|e| internal(cmd, e))?;
        let mut words = doc.snap_words();
        words.dynamic_grid = Some(if start.dynamic_grid { "1" } else { "0" }.into());
        doc.set_snap_words(&words);
    }
    if let Some(seed) = spec.seed {
        seed_page(&mut doc, first, start, seed, notes).map_err(wrong)?;
        if let Some(follow) = follow {
            theme::new_shapes_above(&mut doc, first, 0, follow).map_err(wrong)?;
        }
    }
    for make in rule_sets_of(spec.id) {
        std::sync::Arc::make_mut(&mut doc.validation).import_rule_set(make()).map_err(|e| internal(cmd, e.to_string()))?;
    }
    if !store_ids(&mut doc, start.stencils) {
        return Err(internal(cmd, format!("template `{}` could not name its stencils", spec.id)));
    }
    Ok(doc)
}

/// The rule sets, each active, that a new drawing from the template `id` holds, in their order: the Flowchart Rule Set from a flowchart template, as the reference's does,
/// and `BPMN 2.0` and the DiaCraft BPMN Rule Set from a BPMN template.
fn rule_sets_of(id: &str) -> &'static [fn() -> RuleSet] {
    match id {
        "basic_flowchart" | "cross_functional_flowchart" => &[rule_sets::flowchart],
        _ if is_bpmn(id) => &[rule_sets::bpmn::bpmn, rule_sets::diacraft_bpmn],
        _ => &[],
    }
}

fn configure_page(doc: &mut Document, id: u32, page: &PageSpec, units: crate::stencil::Units) -> std::result::Result<(), draw::Problem> {
    let plain = |n: u8| Measure(f64::from(n), None);
    let mut sheet = doc.counted_mut(&SheetRef::Page(id)).ok_or_else(|| draw::Problem::failed("missing template page"))?;
    let mut put = |name: &str, number: Measure| -> std::result::Result<(), draw::Problem> {
        let value = Value::from_number(number.internal()).ok_or_else(|| draw::Problem::failed("invalid length in a template"))?;
        let mut cell = Cell::constant(value);
        if let Some(unit) = number.1 {
            cell = cell.with_unit(unit.code());
        }
        sheet.set_cell(&CellAddr::direct(name), cell)?;
        Ok(())
    };
    for (name, value) in [
        ("PageWidth", page.extent.0),
        ("PageHeight", page.extent.1),
        ("PageScale", scale_cell(page.scale.0, units)),
        ("DrawingScale", scale_cell(page.scale.1, units)),
        ("PageLeftMargin", page.margin),
        ("PageRightMargin", page.margin),
        ("PageTopMargin", page.margin),
        ("PageBottomMargin", page.margin),
        ("AvenueSizeX", page.avenue.0),
        ("AvenueSizeY", page.avenue.1),
        ("RouteStyle", plain(page.route)),
        ("DrawingSizeType", plain(page.size_type)),
        ("DrawingScaleType", plain(page.scale_type)),
        ("DrawingResizeType", plain(page.resize_type)),
        ("PrintPageOrientation", plain(page.print_orientation)),
        ("InhibitSnap", plain(0)),
        ("UIVisibility", plain(0)),
        ("XGridDensity", plain(8)),
        ("YGridDensity", plain(8)),
        ("XRulerDensity", plain(32)),
        ("YRulerDensity", plain(32)),
        ("XGridSpacing", plain(0)),
        ("YGridSpacing", plain(0)),
        ("XGridOrigin", plain(0)),
        ("YGridOrigin", plain(0)),
        ("XRulerOrigin", plain(0)),
        ("YRulerOrigin", plain(0)),
        ("PageLockReplace", plain(0)),
        ("PageLockDuplicate", plain(0)),
    ]
    .into_iter()
    .chain(page.overrides.iter().copied())
    .chain(page.new_spaces(units).written(page.units_per_inch()).map(|(name, length, unit)| (name, Measure(length, Some(unit)))))
    {
        put(name, value)?;
    }
    if let Some(kind) = size_preset(page.size).and_then(|p| p.paper_kind) {
        put("PaperKind", Measure(f64::from(kind), None))?;
    }
    let layers: Vec<_> = page
        .layers
        .iter()
        .map(|layer| draw::layers::Settings {
            name: Some(layer.name.to_owned()),
            visible: Some(layer.visible),
            print: Some(layer.print),
            snap: Some(layer.snap),
            glue: Some(layer.glue),
            colour: Some(layer.colour),
            ..Default::default()
        })
        .collect();
    if !layers.is_empty() {
        for result in draw::layers::add_layers(doc, id, &layers)? {
            result?;
        }
    }
    if let Some((theme_id, colour, style)) = page.theme {
        let theme = theme::find(theme_id).ok_or_else(|| draw::Problem::failed("missing template theme"))?;
        theme::apply(doc, &[id], Choice::Theme(theme, colour), theme::Base::Root)?;
        let mut sheet = doc.counted_mut(&SheetRef::Page(id)).ok_or_else(|| draw::Problem::failed("missing themed page"))?;
        for (cell, index) in [("VariationColorIndex", colour), ("VariationStyleIndex", style)] {
            sheet.set_cell(&CellAddr::direct(cell), Cell::constant(Value::from_text(&index.to_string())))?;
        }
    }
    Ok(())
}

/// What a template puts on its page (ours): the lanes of a cross-functional flowchart, as long as the page between its margins and so centred
/// across it, each as thick as the template says for the drawing's units (thinner where the page has less room), with the top edge of the frame's title bar on the top margin, on a
/// page that has Auto Size on; or an org chart's Executive, in the middle of the page, an inch below its top edge; or a BPMN pool ([`seed_pool`]).
///
/// **A seed master whose stencil's file could not be had** (the browser) leaves that shape out, and `notes` says so, as a template stencil that cannot be opened is said: the
/// drawing opens all the same. One whose file has not come yet is `not_loaded` (the window waits for the template's files first, [`needs`]).
#[expect(clippy::cast_precision_loss, reason = "a swimlane lane count is far below 2^53, exact in f64")]
fn seed_page(doc: &mut Document, page: u32, start: &Start, seed: Seed, notes: &mut Vec<String>) -> std::result::Result<(), draw::Problem> {
    match seed {
        Seed::Swimlanes { lanes, phases, metric_thickness, us_thickness } => {
            let setup = draw::read_setup(doc, page)?;
            let k = draw::units_per_inch(doc, page);
            let margin = start.page.margin.internal();
            let wanted = if start.units == Units::Metric { metric_thickness } else { us_thickness }.internal();
            // The frame's title bar and the band of the phases stand above the lanes.
            let units = Units::of_page(doc, page);
            let band = if phases > 0 { crate::draw::container::phase_band_inches(units) } else { 0.0 };
            let above = swimlane::frame_heading(1.0, units) + band;
            let length = (setup.width - 2.0 * margin).max(4.0);
            let room = setup.height - 2.0 * margin - above;
            let thickness = wanted.min(room / lanes.max(1) as f64).max(crate::draw::container::MIN_INCHES);
            // **The page has Auto Size on** (ours: the specifications say nothing of a template's page): a lane added past its last sheet makes the page grow, as any shape does.
            draw::set_auto_size(doc, page, true)?;
            swimlane::create(
                doc,
                page,
                Create {
                    dir: Dir::Down,
                    lanes,
                    phases,
                    left: margin * k,
                    top: (setup.height - margin - above) * k,
                    length: length * k,
                    thickness: thickness * k,
                    lane_label: LANE_LABEL,
                    phase_label: PHASE_LABEL,
                    lane_labels: &[],
                    thicknesses: &[],
                    margin: None,
                    phase_band: None,
                    above: 0,
                },
            )
            .map(|_| ())
        }
        Seed::OrgChart => {
            let setup = draw::read_setup(doc, page)?;
            let k = draw::units_per_inch(doc, page);
            let master = crate::stencil::find_master(ORG_CHART_SEED).ok_or_else(|| draw::Problem::failed("the Executive master is missing"))?;
            // The seed is a drop: of the page's chart family, Outline on a new page.
            let master = draw::relayout::org_family::drop_master(doc, page, master).spec;
            if let Some(failure) = store::failure_of_master(master.id) {
                notes.push(format!("the shape `{}` was not placed: {failure}", master.name));
                return Ok(());
            }
            draw::drop_shape(doc, page, master, setup.width / 2.0 * k, (setup.height - 1.0) * k).map(|_| ())
        }
        Seed::Pool => seed_pool(doc, page, start.units, notes),
    }
}

/// The one pool of a blank BPMN drawing, with one lane: what a drop of the Pool master makes, as wide as every pool of the BPMN templates ([`BLANK_POOL`], [`bpmn_shift`]).
fn seed_pool(doc: &mut Document, page: u32, units: Units, notes: &mut Vec<String>) -> std::result::Result<(), draw::Problem> {
    let master = crate::stencil::find_master(POOL_SEED).ok_or_else(|| draw::Problem::failed("the Pool master is missing"))?;
    if let Some(failure) = store::failure_of_master(master.id) {
        notes.push(format!("the shape `{}` was not placed: {failure}", master.name));
        return Ok(());
    }
    let k = draw::units_per_inch(doc, page);
    let ((right, up), (bottom, height)) = (bpmn_shift(units), BLANK_POOL);
    let corner = ((POOL_LEFT + right) * k, (bottom + height + up) * k);
    swimlane_pool::create_as_dropped(doc, page, corner, (POOL_WIDTH * k, height * k), k, 0).map(|_| ())
}

/// **The stencils whose files a new drawing from the template `id` needs**: the stencils the template opens (`units`' variant), then those of the masters its seed drops, each once
/// and in that order, and only the stencils that are files (outside the basic set: the basic set never waits). Empty for an id that is no built-in template. In the browser the window waits for
/// these before it runs `file.new {template}`; the desktop, the command line and MCP read the files inside `file.new`, and wait for nothing.
pub fn needs(id: &str, units: crate::stencil::Units) -> Vec<&'static str> {
    let Some(spec) = super::find(id) else { return Vec::new() };
    let mut found: Vec<&'static str> = spec.start(units).stencils.iter().copied().filter(|stencil| store::has_file(stencil)).collect();
    let seeded = spec.seed.map_or(&[][..], Seed::masters).iter().flat_map(|master| store::files_of_master(master));
    for stencil in seeded {
        if !found.contains(&stencil) {
            found.push(stencil);
        }
    }
    found
}
