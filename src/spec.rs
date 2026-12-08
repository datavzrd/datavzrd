use crate::render::portable::get_column_domain;
use crate::render::portable::DatasetError;
use crate::render::portable::JavascriptFunction;
use crate::spec::ConfigError::{
    ConflictingConfiguration, LinkToMissingView, LogScaleDomainIncludesZero, LogScaleIncludesZero,
    MissingLinkoutColumn, PlotAndTablePresentConfiguration, UnsupportedColorScheme,
    UnsupportedHeaderColorScheme, ValueOutsideDomain, WrongColumnTypeMidDomain,
    WrongDomainLengthWithMidDomain, WrongRangeLengthWithMidDomain,
};
use crate::utils::column_position;
use crate::utils::column_store::DatasetSummary;
use crate::utils::column_type::{classify_table, ColumnType};
use anyhow::{anyhow, Result};
use anyhow::{bail, Context};
use derefable::Derefable;
use fancy_regex::Regex;
use itertools::Itertools;

use crate::spells::SpellSpec;
use format_serde_error::SerdeError;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use serde_with::skip_serializing_none;
use std::collections::HashMap;
use std::fmt;
use std::fmt::Debug;
use std::fs;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;
use std::sync::LazyLock;
use thiserror::Error;

#[skip_serializing_none]
#[derive(JsonSchema, Derefable, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ItemsSpec {
    #[serde(default, rename = "name")]
    pub report_name: String,
    pub datasets: HashMap<String, DatasetSpecs>,
    #[deref]
    pub default_view: Option<String>,
    #[serde(
        default = "default_single_page_threshold",
        skip_serializing_if = "is_default_in_memory_rows"
    )]
    pub max_in_memory_rows: usize,
    pub views: HashMap<String, ItemSpecs>,
    pub aux_libraries: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub webview_controls: bool,
}

impl ItemsSpec {
    pub fn new(report_name: String) -> Self {
        ItemsSpec {
            report_name,
            datasets: HashMap::new(),
            default_view: None,
            max_in_memory_rows: default_single_page_threshold(),
            views: HashMap::new(),
            aux_libraries: None,
            webview_controls: false,
        }
    }

    pub fn from_file<P: AsRef<Path> + Debug>(path: P) -> Result<ItemsSpec> {
        let config_file = fs::read_to_string(&path).context(format!(
            "Could not find config file under given path {:?}",
            path
        ))?;
        let config_file = config_file.trim_start_matches('\u{feff}');
        if config_file.is_empty() {
            bail!(ConfigError::EmptyConfigFile);
        }
        // serde_yaml reports errors at the end of the file on the line after the last one,
        // but format_serde_error only prints the message if that line exists in the input
        let mut items_spec: ItemsSpec = serde_yaml::from_str(config_file)
            .map_err(|err| SerdeError::new(format!("{config_file}\n"), err))?;
        items_spec.preprocess()?;
        Ok(items_spec)
    }

    pub fn preprocess(&mut self) -> Result<()> {
        for dataset in self.datasets.values_mut() {
            dataset.preprocess()?;
        }
        for (name, dataset) in &self.datasets {
            if dataset.header_rows == 0 {
                bail!(ConfigError::NoHeaderRows {
                    dataset: name.to_string(),
                })
            }
            dataset.reader()?.validate()?;
            let lines = dataset
                .reader()?
                .records()?
                .take(dataset.header_rows)
                .count()
                + 1;
            if lines < dataset.header_rows {
                bail!(ConfigError::NotEnoughHeaderRows {
                    dataset: name.to_string(),
                    path: dataset.path.clone(),
                    header_rows: dataset.header_rows,
                    lines,
                })
            }
        }
        for (name, spec) in self.views.iter_mut() {
            if let Some(spell) = spec.spell.as_ref() {
                let rendered_spec = spell.render_item_spec()?;
                *spec = spec.merge_item_specs(&rendered_spec)?;
            }
            if spec.page_size == 0 {
                bail!(ConfigError::InvalidPageSize {
                    view: name.to_string(),
                })
            }
            if spec.render_table.is_some()
                && spec.render_plot.is_none()
                && spec.render_img.is_none()
            {
                let dataset_name = if let Some(dataset) = spec.dataset.as_ref() {
                    dataset
                } else {
                    bail!(ConfigError::MissingDatasetProperty {
                        view: name.to_string()
                    })
                };
                let dataset = match self.datasets.get(dataset_name) {
                    Some(dataset) => dataset,
                    None => {
                        bail!(DatasetError::NotFound {
                            dataset_name: spec.dataset.as_ref().unwrap().clone()
                        })
                    }
                };
                let max_in_memory_rows = spec.max_in_memory_rows.unwrap_or(self.max_in_memory_rows);
                spec.preprocess_columns(dataset, max_in_memory_rows)?;
            }
        }
        Ok(())
    }

    pub fn needs_excel_sheet(&self) -> bool {
        self.datasets.values().any(|dataset| dataset.offer_excel)
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(view) = &self.default_view {
            if !self.views.contains_key(view) {
                bail!(ConfigError::MissingDefaultView {
                    view: view.to_string()
                })
            }
        }
        for (name, view) in &self.views {
            let mut components = Path::new(name).components();
            if !matches!(
                (components.next(), components.next()),
                (Some(Component::Normal(_)), None)
            ) {
                bail!(ConfigError::InvalidViewName {
                    view: name.to_string()
                })
            }
            if let Some(render_table) = &view.render_table {
                let custom_plots = render_table
                    .columns
                    .iter()
                    .filter_map(|(column, spec)| {
                        spec.custom_plot.as_ref().map(|plot| (column, plot))
                    })
                    .chain(render_table.additional_columns.iter().flatten().filter_map(
                        |(column, spec)| spec.custom_plot.as_ref().map(|plot| (column, plot)),
                    ));
                for (column, custom_plot) in custom_plots {
                    if custom_plot.plot_data.is_empty() {
                        bail!(ConfigError::CustomPlotMissingData {
                            view: name.to_string(),
                            column: column.to_string(),
                        })
                    }
                    if custom_plot.schema.is_none() && custom_plot.schema_path.is_none() {
                        bail!(ConfigError::CustomPlotMissingSpec {
                            view: name.to_string(),
                            column: column.to_string(),
                        })
                    }
                }
                for (column, field, source) in
                    javascript_functions(&render_table.columns, &render_table.additional_columns)
                {
                    if !JavascriptFunction(source.to_owned()).is_valid() {
                        bail!(ConfigError::InvalidJavascriptFunction {
                            view: name.to_string(),
                            column: column.to_string(),
                            field: field.to_string(),
                        })
                    }
                }
                if view.datasets.is_none() && view.render_img.is_none() {
                    if view.dataset.is_none() {
                        bail!(ConfigError::MissingDatasetProperty {
                            view: name.to_string()
                        })
                    }
                    if !self.datasets.contains_key(view.dataset.as_ref().unwrap()) {
                        bail!(ConfigError::MissingDataset {
                            dataset: view.dataset.as_ref().unwrap().to_string()
                        })
                    }
                    if !render_table.columns.is_empty() && view.render_plot.is_some() {
                        bail!(PlotAndTablePresentConfiguration {
                            view: name.to_string()
                        });
                    }
                    let dataset = self.datasets.get(view.dataset.as_ref().unwrap()).unwrap();
                    if let Some(headers) = &render_table.headers {
                        if headers.get(&0_u32).is_some() {
                            bail!(ConfigError::HeadersFirstColumnCustomized {
                                view: name.to_string()
                            })
                        }
                        if let Some(row) = headers
                            .keys()
                            .find(|row| **row as usize >= dataset.header_rows)
                        {
                            bail!(ConfigError::MissingHeaderRow {
                                view: name.to_string(),
                                row: *row,
                                header_rows: dataset.header_rows,
                            })
                        }
                    }
                    let mut reader = dataset.reader()?;
                    let titles = reader.headers()?.iter().map(|s| s.to_owned()).collect_vec();
                    let column_types = classify_table(dataset, false)?;
                    for (column, render_columns) in &render_table.columns {
                        if !titles.contains(column) && !render_columns.optional.unwrap() {
                            bail!(ConfigError::MissingColumn {
                                column: column.to_string(),
                                view: name.to_string(),
                                columns: titles.join(", "),
                            })
                        }
                        if titles.contains(column) {
                            let mut possible_conflicting = Vec::new();
                            if render_columns.ellipsis.is_some() {
                                possible_conflicting.push("ellipsis".to_string());
                            }
                            if render_columns.link_to_url.is_some() {
                                possible_conflicting.push("link-to-url".to_string());
                            }
                            if render_columns.custom.is_some() {
                                possible_conflicting.push("custom".to_string());
                            }
                            if render_columns.custom_plot.is_some() {
                                possible_conflicting.push("custom-plot".to_string());
                            }
                            if let Some(plot) = &render_columns.plot {
                                if plot.heatmap.is_some() {
                                    possible_conflicting.push("heatmap".to_string());
                                }
                                if plot.tick_plot.is_some() {
                                    possible_conflicting.push("ticks".to_string());
                                }
                                if plot.bar_plot.is_some() {
                                    possible_conflicting.push("bars".to_string());
                                }
                                if plot.bubble_plot.is_some() {
                                    possible_conflicting.push("bubbles".to_string());
                                }
                                if plot.pills.is_some() {
                                    possible_conflicting.push("pills".to_string());
                                }
                            }
                            let has =
                                |feature: &str| possible_conflicting.iter().any(|c| c == feature);
                            let allowed_pairing = possible_conflicting.len() == 2
                                && ((has("heatmap") && (has("ellipsis") || has("link-to-url")))
                                    || (has("pills") && has("link-to-url")));
                            if possible_conflicting.len() > 1 && !allowed_pairing {
                                bail!(ConflictingConfiguration {
                                    view: name.to_string(),
                                    column: column.to_string(),
                                    conflict: possible_conflicting
                                })
                            }
                            if let Some(link_to_url) = &render_columns.link_to_url {
                                if link_to_url.entries.is_empty() {
                                    bail!(ConfigError::LinkToUrlMissingUrl {
                                        view: name.to_string(),
                                        column: column.to_string()
                                    })
                                }
                            }
                            if let Some(custom_plot) = &render_columns.custom_plot {
                                if let Some(spec) = custom_plot.schema.as_deref() {
                                    if serde_json::from_str::<serde_json::Value>(spec).is_err() {
                                        bail!(ConfigError::InvalidCustomPlotSpec {
                                            view: name.to_string(),
                                            column: column.to_string(),
                                        })
                                    }
                                }
                            }
                            if let Some(plot_spec) = &render_columns.plot {
                                if let Some(pills) = &plot_spec.pills {
                                    if pills.color_scheme.is_empty() && pills.color_range.is_empty()
                                    {
                                        bail!(ConfigError::PillsMissingColorDefinition {
                                            view: name.to_string(),
                                            column: column.to_string()
                                        })
                                    }
                                    if !pills.color_scheme.is_empty()
                                        && !is_categorical_scheme(&pills.color_scheme)
                                    {
                                        bail!(UnsupportedColorScheme {
                                            view: name.to_string(),
                                            column: column.to_string(),
                                            scheme: pills.color_scheme.to_string(),
                                            options: CATEGORICAL_SCHEMES.map(String::from).into()
                                        })
                                    }
                                }
                                let domain = if let Some(tick_plot) = &plot_spec.tick_plot {
                                    tick_plot.domain.clone()
                                } else if let Some(bar_plot) = &plot_spec.bar_plot {
                                    bar_plot.domain.clone()
                                } else if let Some(heatmap) = &plot_spec.heatmap {
                                    if !heatmap.color_scheme.is_empty()
                                        && heatmap.scale_type.is_quantitative()
                                        && SequentialScheme::from_str(&heatmap.color_scheme)
                                            .is_err()
                                    {
                                        bail!(UnsupportedColorScheme {
                                            view: name.to_string(),
                                            column: column.to_string(),
                                            scheme: heatmap.color_scheme.to_string(),
                                            options: SequentialScheme::all()
                                                .iter()
                                                .map(|s| s.to_string())
                                                .collect()
                                        })
                                    }
                                    if !heatmap.color_scheme.is_empty()
                                        && heatmap.scale_type == ScaleType::Ordinal
                                        && !is_categorical_scheme(&heatmap.color_scheme)
                                    {
                                        bail!(UnsupportedColorScheme {
                                            view: name.to_string(),
                                            column: column.to_string(),
                                            scheme: heatmap.color_scheme.to_string(),
                                            options: CATEGORICAL_SCHEMES.map(String::from).into()
                                        })
                                    }
                                    if heatmap.vega_type.is_none()
                                        && heatmap.color_scheme.is_empty()
                                        && heatmap.color_range.0.is_empty()
                                    {
                                        bail!(ConfigError::HeatmapMissingColorDefinition {
                                            view: name.to_string(),
                                            column: column.to_string()
                                        })
                                    }
                                    if heatmap.domain_mid.is_some() {
                                        if column_types
                                            .get(column)
                                            .is_some_and(|ct| !ct.is_numeric())
                                            && !dataset.is_empty()?
                                        {
                                            bail!(WrongColumnTypeMidDomain {
                                                view: name.to_string(),
                                                column: column.to_string(),
                                            })
                                        }
                                        if heatmap.color_range.0.len() != 3 {
                                            bail!(WrongRangeLengthWithMidDomain {
                                                view: name.to_string(),
                                                column: column.to_string(),
                                            })
                                        }
                                        if let Some(heatmap_domain) = &heatmap.domain {
                                            if heatmap_domain.len() != 3 {
                                                bail!(WrongDomainLengthWithMidDomain {
                                                    view: name.to_string(),
                                                    column: column.to_string(),
                                                })
                                            }
                                        }
                                    }
                                    if let Some(domain) = &heatmap.domain {
                                        if let Some(colum_type) = column_types.get(column) {
                                            if colum_type == &ColumnType::Float {
                                                Some(
                                                    domain
                                                        .iter()
                                                        .map(|d| f32::from_str(d).unwrap())
                                                        .collect_vec(),
                                                )
                                            } else {
                                                None
                                            }
                                        } else {
                                            None
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                };
                                let scale_type = if let Some(tick_plot) = &plot_spec.tick_plot {
                                    Some(tick_plot.scale_type)
                                } else if let Some(bar_plot) = &plot_spec.bar_plot {
                                    Some(bar_plot.scale_type)
                                } else {
                                    plot_spec.heatmap.as_ref().map(|heatmap| heatmap.scale_type)
                                };
                                let clamp = if let Some(heatmap) = &plot_spec.heatmap {
                                    heatmap.clamp
                                } else {
                                    false
                                };
                                if let Some(domain) = domain {
                                    let colum_pos = column_position(column, dataset)?;
                                    for record in dataset.records()? {
                                        let value = record.get(colum_pos).unwrap();
                                        if let Ok(value) = value.parse::<f32>() {
                                            if (value < domain[0]
                                                || value > domain[domain.len() - 1])
                                                && !clamp
                                            {
                                                bail!(ValueOutsideDomain {
                                                    view: name.to_string(),
                                                    column: column.to_string(),
                                                    value
                                                })
                                            }
                                            if let Some(scale_type) = scale_type {
                                                if scale_type == ScaleType::Log && value <= 0_f32 {
                                                    bail!(LogScaleIncludesZero {
                                                        view: name.to_string(),
                                                        column: column.to_string(),
                                                        value
                                                    })
                                                }
                                            }
                                        }
                                    }
                                    if let Some(scale) = scale_type {
                                        if scale == ScaleType::Log
                                            && domain[0] <= 0_f32
                                            && 0_f32 <= domain[domain.len() - 1]
                                        {
                                            bail!(LogScaleDomainIncludesZero {
                                                view: name.to_string(),
                                                column: column.to_string(),
                                            })
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(headers) = &render_table.headers {
                        for (row, header) in headers {
                            if let Some(heatmap) =
                                header.plot.as_ref().and_then(|plot| plot.heatmap.as_ref())
                            {
                                if !heatmap.color_scheme.is_empty()
                                    && heatmap.scale_type.is_quantitative()
                                    && SequentialScheme::from_str(&heatmap.color_scheme).is_err()
                                {
                                    bail!(UnsupportedHeaderColorScheme {
                                        view: name.to_string(),
                                        row: *row,
                                        scheme: heatmap.color_scheme.to_string(),
                                        options: SequentialScheme::all()
                                            .iter()
                                            .map(|s| s.to_string())
                                            .collect()
                                    })
                                }
                                if !heatmap.color_scheme.is_empty()
                                    && heatmap.scale_type == ScaleType::Ordinal
                                    && !is_categorical_scheme(&heatmap.color_scheme)
                                {
                                    bail!(UnsupportedHeaderColorScheme {
                                        view: name.to_string(),
                                        row: *row,
                                        scheme: heatmap.color_scheme.to_string(),
                                        options: CATEGORICAL_SCHEMES.map(String::from).into()
                                    })
                                }
                            }
                        }
                    }
                }
            }
            if let Some(render_plot) = &view.render_plot {
                if render_plot.schema.is_none() && render_plot.schema_path.is_none() {
                    bail!(ConfigError::RenderPlotMissingSpec {
                        view: name.to_string(),
                    })
                }
                if let Some(spec) = render_plot.schema.as_deref() {
                    if serde_json::from_str::<serde_json::Value>(spec).is_err() {
                        bail!(ConfigError::InvalidRenderPlotSpec {
                            view: name.to_string(),
                        })
                    }
                }
                if let Some(datasets) = &view.datasets {
                    for dataset in datasets.values() {
                        if !self.datasets.contains_key(dataset) {
                            bail!(ConfigError::MissingDataset {
                                dataset: dataset.to_string()
                            })
                        }
                    }
                }
            }
        }
        for (name, dataset) in &self.datasets {
            if let Some(linkouts) = &dataset.links {
                for (link_name, link) in linkouts {
                    link.validate(link_name.to_string())?;
                    let mut reader = dataset.reader()?;
                    let titles = reader.headers()?.iter().map(|s| s.to_owned()).collect_vec();
                    if !titles.contains(&link.column) {
                        bail!(MissingLinkoutColumn {
                            column: link.column.to_string(),
                            dataset: name.to_string(),
                            path: dataset.path.display().to_string(),
                            link: link_name.to_string(),
                        })
                    }
                    if let Some(view) = &link.view {
                        if !view.contains("{value}") && !self.views.contains_key(view) {
                            bail!(LinkToMissingView {
                                view: view.to_string(),
                                link: link_name.to_string()
                            })
                        }
                    }
                    if let Some(table_row) = &link.table_row {
                        let Some((table, linked_column)) = table_row.split_once('/') else {
                            bail!(ConfigError::InvalidTableRow {
                                table_row: table_row.to_string(),
                                link: link_name.to_string(),
                            })
                        };
                        if let Some(table_spec) = self.views.get(table) {
                            if let Some(table_dataset) = &table_spec.dataset {
                                if let Some(dataset) = self.datasets.get(table_dataset) {
                                    let mut reader = dataset.reader()?;
                                    let titles = reader
                                        .headers()?
                                        .iter()
                                        .map(|s| s.to_owned())
                                        .collect_vec();
                                    if !titles.contains(&linked_column.to_string()) {
                                        bail!(ConfigError::LinkToMissingColumn {
                                            view: table.to_string(),
                                            column: linked_column.to_string(),
                                            path: dataset.path.display().to_string(),
                                            link: link_name.to_string()
                                        })
                                    }
                                } else {
                                    bail!(ConfigError::MissingDataset {
                                        dataset: table_dataset.to_string()
                                    })
                                }
                            } else {
                                bail!(ConfigError::LinkToViewWithoutDataset {
                                    view: table.to_string(),
                                    link: link_name.to_string()
                                })
                            }
                        } else {
                            bail!(LinkToMissingView {
                                view: table.to_string(),
                                link: link_name.to_string()
                            })
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn default_single_page_threshold() -> usize {
    20000_usize
}

pub fn default_page_size() -> usize {
    20
}

fn default_header_size() -> usize {
    1_usize
}

fn default_render_table() -> Option<RenderTableSpecs> {
    Some(RenderTableSpecs {
        columns: HashMap::from([]),
        additional_columns: None,
        headers: None,
    })
}

fn default_links() -> Option<HashMap<String, LinkSpec>> {
    Some(HashMap::new())
}
#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct DatasetSpecs {
    pub path: PathBuf,
    #[serde(default)]
    pub separator: char,
    #[serde(
        default = "default_header_size",
        rename = "headers",
        skip_serializing_if = "is_default_header_size"
    )]
    pub header_rows: usize,
    #[serde(default = "default_links")]
    pub links: Option<HashMap<String, LinkSpec>>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub offer_excel: bool,
}

impl DatasetSpecs {
    pub fn preprocess(&mut self) -> Result<()> {
        if self.separator == char::default() {
            self.separator = self.default_separator()?;
        }
        self.links.get_or_insert_default();
        Ok(())
    }

    pub fn size(&self) -> Result<usize> {
        Ok(self.records()?.count())
    }

    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.size()? == 0)
    }

    /// Returns the records of the dataset without its additional header rows
    pub fn records(&self) -> Result<impl Iterator<Item = Vec<String>>> {
        Ok(self.reader()?.records()?.skip(self.header_rows - 1))
    }

    /// Returns the records of the dataset as maps from column name to value
    pub fn keyed_records(&self) -> Result<impl Iterator<Item = HashMap<String, String>>> {
        let headers = self.reader()?.headers()?;
        Ok(self
            .records()?
            .map(move |row| headers.iter().cloned().zip(row).collect()))
    }

    pub fn reader(&self) -> Result<readervzrd::FileReader> {
        let path = &self.path.to_str().ok_or(anyhow!(
            "Failed to convert given path to string: {}",
            self.path.display()
        ))?;
        let reader = readervzrd::FileReader::new(path, Some(self.separator)).context(format!(
            "Failed to read dataset from path {}",
            self.path.display()
        ))?;
        Ok(reader)
    }

    pub fn default_separator(&self) -> Result<char> {
        let path = self.path.to_string_lossy();
        if path.strip_suffix(".gz").unwrap_or(&path).ends_with(".tsv") {
            Ok('\t')
        } else {
            Ok(',')
        }
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ItemSpecs {
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub narrow: bool,
    pub dataset: Option<String>,
    pub datasets: Option<HashMap<String, String>>,
    #[serde(
        default = "default_page_size",
        skip_serializing_if = "is_default_page_size"
    )]
    pub page_size: usize,
    #[serde(skip)]
    pub single_page_page_size: usize,
    #[serde(rename = "desc")]
    pub description: Option<String>,
    #[serde(default = "default_render_table")]
    pub render_table: Option<RenderTableSpecs>,
    #[serde(default)]
    pub render_plot: Option<RenderPlotSpec>,
    #[serde(default)]
    pub render_html: Option<RenderHtmlSpec>,
    #[serde(default)]
    pub render_img: Option<RenderImgSpec>,
    #[serde(default)]
    pub max_in_memory_rows: Option<usize>,
    #[serde(default)]
    pub spell: Option<SpellSpec>,
}

impl ItemSpecs {
    fn merge_item_specs(&self, other: &ItemSpecs) -> Result<ItemSpecs> {
        let mut merged = self.clone();
        merged.hidden |= other.hidden;
        merged.narrow |= other.narrow;
        if let Some(dataset) = &other.dataset {
            merged.dataset = Some(dataset.to_string());
        }
        if let Some(datasets) = &other.datasets {
            merged.datasets = Some(datasets.clone());
        }
        if other.page_size != default_page_size() {
            merged.page_size = other.page_size;
        }
        if let Some(description) = &other.description {
            merged.description = Some(description.to_string());
        }
        if let Some(render_table) = &other.render_table {
            merged.render_table = Some(render_table.clone());
        }
        if let Some(render_plot) = &other.render_plot {
            merged.render_plot = Some(render_plot.clone());
        }
        if let Some(render_html) = &other.render_html {
            merged.render_html = Some(render_html.clone());
        }
        if let Some(render_img) = &other.render_img {
            merged.render_img = Some(render_img.clone());
        }
        if let Some(max_in_memory_rows) = &other.max_in_memory_rows {
            merged.max_in_memory_rows = Some(*max_in_memory_rows);
        }
        Ok(merged)
    }
}

/// Returns the custom javascript functions of the given columns with the column and field they are defined in.
pub(crate) fn javascript_functions<'a>(
    columns: &'a HashMap<String, RenderColumnSpec>,
    additional_columns: &'a Option<HashMap<String, AdditionalColumnSpec>>,
) -> impl Iterator<Item = (&'a String, &'static str, &'a str)> {
    let columns = columns.iter().flat_map(|(column, spec)| {
        [
            ("custom", spec.custom.as_deref()),
            (
                "link-to-url custom-content",
                spec.link_to_url
                    .as_ref()
                    .and_then(|link| link.custom_content.as_deref()),
            ),
            (
                "custom-plot data",
                spec.custom_plot
                    .as_ref()
                    .map(|plot| plot.plot_data.as_str()),
            ),
            (
                "heatmap custom-content",
                spec.plot
                    .as_ref()
                    .and_then(|plot| plot.heatmap.as_ref())
                    .and_then(|heatmap| heatmap.custom_content.as_deref()),
            ),
        ]
        .map(|(field, source)| (column, field, source))
    });
    let additional_columns = additional_columns
        .iter()
        .flatten()
        .flat_map(|(column, spec)| {
            [
                ("value", Some(spec.value.as_str())),
                (
                    "custom-plot data",
                    spec.custom_plot
                        .as_ref()
                        .map(|plot| plot.plot_data.as_str()),
                ),
            ]
            .map(|(field, source)| (column, field, source))
        });
    columns
        .chain(additional_columns)
        .filter_map(|(column, field, source)| Some((column, field, source?)))
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RenderTableSpecs {
    #[serde(default)]
    pub columns: HashMap<String, RenderColumnSpec>,
    #[serde(default, rename = "add-columns")]
    pub additional_columns: Option<HashMap<String, AdditionalColumnSpec>>,
    #[serde(default)]
    pub headers: Option<HashMap<u32, HeaderSpecs>>,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct AdditionalColumnSpec {
    #[serde(default = "default_value_function")]
    pub value: String,
    #[serde(default)]
    pub display_mode: DisplayMode,
    #[serde(default)]
    pub custom_plot: Option<CustomPlot>,
    #[serde(default)]
    pub link_to_url: Option<LinkToUrlSpec>,
}

fn default_value_function() -> String {
    String::from("function(row) { return '' }")
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct HeaderSpecs {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub plot: Option<PlotSpec>,
    #[serde(default)]
    pub display_mode: HeaderDisplayMode,
    #[serde(default)]
    pub ellipsis: Option<u32>,
}

static INDEX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^index\(([0-9]+)\)$").unwrap());

static REGEX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^regex\((?:'|")(.+)(?:'|")\)$"#).unwrap());

static RANGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^range\(([0-9]+,[0-9]+)\)$").unwrap());

fn get_first_match_group(regex: &Regex, key: &str) -> String {
    regex
        .captures_iter(key)
        .collect_vec()
        .pop()
        .unwrap()
        .unwrap()
        .get(1)
        .unwrap()
        .as_str()
        .to_string()
}

impl ItemSpecs {
    /// Preprocesses columns with index and regex notation
    fn preprocess_columns(
        &mut self,
        dataset: &DatasetSpecs,
        single_page_threshold: usize,
    ) -> Result<()> {
        let mut indexed_keys = HashMap::new();
        let rows = &dataset.records()?.count();
        self.single_page_page_size = self.page_size;
        if rows <= &single_page_threshold {
            self.page_size = *rows;
        }
        let headers = dataset.reader()?.headers()?;
        for (key, render_column_specs) in self.render_table.as_ref().unwrap().columns.iter() {
            let mut apply_indexed_config = |index: usize| {
                match headers.get(index) {
                    None => {
                        bail!(ConfigError::IndexTooLarge {
                            index,
                            header_length: headers.len(),
                            table_path: dataset.path.clone(),
                        })
                    }
                    Some(k) => {
                        if indexed_keys
                            .insert(k.to_string(), render_column_specs.clone())
                            .is_some()
                        {
                            bail!(ConfigError::DuplicateColumn {
                                column: k.to_string(),
                                table_path: dataset.path.clone(),
                            })
                        };
                    }
                }
                Ok(())
            };
            if INDEX_RE.is_match(key).unwrap() {
                let index = usize::from_str(&get_first_match_group(&INDEX_RE, key))?;
                apply_indexed_config(index)?;
            } else if RANGE_RE.is_match(key).unwrap() {
                let group = get_first_match_group(&RANGE_RE, key);
                let range = group.split_once(',').unwrap();
                let from = usize::from_str(range.0)?;
                let to = usize::from_str(range.1)?;
                for index in from..to {
                    apply_indexed_config(index)?;
                }
            } else if REGEX_RE.is_match(key).unwrap() {
                let pattern = get_first_match_group(&REGEX_RE, key);
                let regex = Regex::new(&pattern)
                    .context(format!("Failed to parse provided column regex {key}."))?;
                for header in headers
                    .iter()
                    .filter(|header| regex.is_match(header).unwrap())
                {
                    if indexed_keys
                        .insert(header.to_string(), render_column_specs.clone())
                        .is_some()
                    {
                        bail!(ConfigError::DuplicateColumn {
                            column: header.to_string(),
                            table_path: dataset.path.clone()
                        })
                    }
                }
            } else if indexed_keys
                .insert(key.to_string(), render_column_specs.clone())
                .is_some()
            {
                bail!(ConfigError::DuplicateColumn {
                    column: key.to_string(),
                    table_path: dataset.path.clone(),
                })
            }
        }
        if self.render_table.is_some() {
            let needs_summary = indexed_keys.iter().any(|(title, spec)| {
                headers.contains(title)
                    && spec
                        .plot
                        .as_ref()
                        .and_then(|plot| plot.heatmap.as_ref())
                        .is_some_and(|heatmap| heatmap.domain.is_none())
            });
            let summary = if needs_summary {
                Some(DatasetSummary::build(dataset)?)
            } else {
                None
            };
            for (title, render_column_specs) in indexed_keys.iter_mut() {
                if headers.contains(title) {
                    render_column_specs.preprocess(dataset, summary.as_ref(), title)?;
                }
            }
        }
        self.render_table = Some(RenderTableSpecs {
            columns: indexed_keys,
            additional_columns: self.render_table.clone().unwrap().additional_columns,
            headers: self.render_table.clone().unwrap().headers,
        });
        let mut rendered_spells = HashMap::new();
        for (key, render_column_specs) in self.render_table.as_ref().unwrap().columns.iter() {
            if let Some(spell) = &render_column_specs.spell {
                let spell_column_spec = spell.render_column_spec()?;
                rendered_spells.insert(
                    key.to_string(),
                    render_column_specs
                        .merge_render_column_spec(spell_column_spec)?
                        .apply_defaults()?,
                );
            } else {
                rendered_spells.insert(
                    key.to_string(),
                    render_column_specs.clone().apply_defaults()?,
                );
            }
        }
        self.render_table = Some(RenderTableSpecs {
            columns: rendered_spells,
            additional_columns: self.render_table.clone().unwrap().additional_columns,
            headers: self.render_table.clone().unwrap().headers,
        });
        // Generate default RenderColumnSpecs for columns that are not specified in the config
        for header in headers {
            if !self
                .render_table
                .as_ref()
                .unwrap()
                .columns
                .contains_key(&header)
            {
                self.render_table
                    .as_mut()
                    .unwrap()
                    .columns
                    .insert(header.to_string(), Default::default());
            }
        }
        Ok(())
    }
}

fn default_precision() -> u32 {
    2_u32
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RenderColumnSpec {
    #[serde(default, skip_serializing_if = "is_default_flag")]
    pub optional: Option<bool>,
    #[serde(default, skip_serializing_if = "is_default_precision")]
    pub precision: Option<u32>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub custom: Option<String>,
    #[serde(default)]
    pub custom_path: Option<String>,
    #[serde(default, skip_serializing_if = "is_default_display_mode")]
    pub display_mode: Option<DisplayMode>,
    #[serde(default)]
    pub link_to_url: Option<LinkToUrlSpec>,
    #[serde(default)]
    pub plot: Option<PlotSpec>,
    #[serde(default)]
    pub custom_plot: Option<CustomPlot>,
    #[serde(default)]
    pub ellipsis: Option<u32>,
    #[serde(default, skip_serializing_if = "is_default_flag")]
    pub plot_view_legend: Option<bool>,
    #[serde(default)]
    pub spell: Option<SpellSpec>,
}

impl Default for RenderColumnSpec {
    fn default() -> Self {
        RenderColumnSpec {
            optional: Some(false),
            precision: Some(default_precision()),
            label: None,
            custom: None,
            custom_path: None,
            display_mode: Some(DisplayMode::Normal),
            link_to_url: None,
            plot: None,
            custom_plot: None,
            ellipsis: None,
            plot_view_legend: Some(false),
            spell: None,
        }
    }
}

impl RenderColumnSpec {
    fn merge_render_column_spec(&self, other: RenderColumnSpec) -> Result<RenderColumnSpec> {
        let mut merged = self.clone();
        if let Some(optional) = other.optional {
            merged.optional = Some(optional);
        }
        if let Some(precision) = other.precision {
            merged.precision = Some(precision);
        }
        if let Some(label) = &other.label {
            merged.label = Some(label.to_string());
        }
        if let Some(custom) = &other.custom {
            merged.custom = Some(custom.to_string());
        }
        merged.custom_path = None; // custom_path is not merged since it is already processed when spell is fetched.
        if let Some(display_mode) = other.display_mode {
            merged.display_mode = Some(display_mode);
        }
        if let Some(link_to_url) = &other.link_to_url {
            merged.link_to_url = Some(link_to_url.clone());
        }
        if let Some(plot) = &other.plot {
            merged.plot = Some(plot.clone());
        }
        if let Some(custom_plot) = &other.custom_plot {
            merged.custom_plot = Some(custom_plot.clone());
        }
        if let Some(ellipsis) = &other.ellipsis {
            merged.ellipsis = Some(*ellipsis);
        }
        if let Some(plot_view_legend) = other.plot_view_legend {
            merged.plot_view_legend = Some(plot_view_legend);
        }
        Ok(merged)
    }

    fn apply_defaults(&mut self) -> Result<RenderColumnSpec> {
        let mut with_defaults = self.clone();
        if self.display_mode.is_none() {
            with_defaults.display_mode = Some(DisplayMode::Normal);
        }
        if self.optional.is_none() {
            with_defaults.optional = Some(false);
        }
        if self.precision.is_none() {
            with_defaults.precision = Some(default_precision());
        }
        if self.plot_view_legend.is_none() {
            with_defaults.plot_view_legend = Some(false);
        }
        Ok(with_defaults)
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub struct LinkToUrlSpec {
    #[serde(flatten)]
    pub entries: HashMap<String, LinkToUrlSpecEntry>,
    pub custom_content: Option<String>,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct LinkToUrlSpecEntry {
    url: String,
    #[serde(default = "default_new_window")]
    new_window: bool,
    #[serde(default = "default_url_encode")]
    url_encode: bool,
}

fn default_new_window() -> bool {
    true
}

fn default_url_encode() -> bool {
    true
}

#[derive(JsonSchema, Default, Deserialize, Serialize, Debug, Clone, PartialEq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    #[default]
    Normal,
    Detail,
    Hidden,
    Available,
    Pinned,
}

#[derive(JsonSchema, Default, Deserialize, Serialize, Debug, Clone, PartialEq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum HeaderDisplayMode {
    #[default]
    Normal,
    Hidden,
}

impl RenderColumnSpec {
    fn preprocess(
        &mut self,
        dataset: &DatasetSpecs,
        summary: Option<&DatasetSummary>,
        title: &str,
    ) -> Result<()> {
        if !dataset.is_empty()? {
            if let Some(plot) = &mut self.plot {
                if let Some(ticks) = &mut plot.tick_plot {
                    ticks.preprocess(dataset)?;
                } else if let Some(heatmap) = &mut plot.heatmap {
                    heatmap.preprocess(dataset, summary, title)?;
                } else if let Some(bars) = &mut plot.bar_plot {
                    bars.preprocess(dataset)?;
                } else if let Some(pills) = &mut plot.pills {
                    pills.preprocess(dataset, title)?;
                } else if let Some(bubbles) = &mut plot.bubble_plot {
                    bubbles.preprocess(dataset)?;
                }
            }
        }
        if let Some(path) = self.custom_path.as_ref() {
            let mut file =
                File::open(path).with_context(|| format!("Could not read file {path:?}"))?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            self.custom = Some(contents);
        }
        Ok(())
    }
}

impl TickPlot {
    fn preprocess(&mut self, dataset: &DatasetSpecs) -> Result<()> {
        if let Some(color_definition) = &mut self.color {
            color_definition.preprocess()?;
        }
        self.aux_domain_columns.preprocess(dataset)
    }
}

impl Heatmap {
    fn preprocess(
        &mut self,
        dataset: &DatasetSpecs,
        summary: Option<&DatasetSummary>,
        title: &str,
    ) -> Result<()> {
        self.aux_domain_columns.preprocess(dataset)?;
        self.scale_type.preprocess();
        match self.vega_type {
            Some(VegaType::Nominal) | Some(VegaType::Ordinal) => {
                self.scale_type = ScaleType::Ordinal;
                self.color_scheme = "category20".to_string();
            }
            Some(VegaType::Quantitative) => {
                self.scale_type = ScaleType::Linear;
                self.color_scheme = "blues".to_string();
            }
            _ => {}
        }
        if self.scale_type == ScaleType::None {
            bail!(ConfigError::HeatmapMissingScale {
                column: title.to_string()
            })
        }
        if self.domain.is_none() {
            let d = get_column_domain(title, summary.unwrap(), self)?;
            let domain: Vec<String> = if self.scale_type.is_quantitative() {
                let floating_domain: Vec<f64> = serde_json::from_str(&d).map_err(|_| {
                    ConfigError::NonNumericQuantitativeColumn {
                        column: title.to_string(),
                        path: dataset.path.clone(),
                    }
                })?;
                floating_domain.iter().map(|x| x.to_string()).collect()
            } else {
                serde_json::from_str(&d)?
            };
            self.domain = Some(domain);
        }
        if let Some(domain_mid) = &self.domain_mid {
            let old_domain = self.domain.as_mut().unwrap();
            old_domain.insert(1, domain_mid.to_string());
            self.domain = Some(old_domain.to_owned())
        }
        if !self.color_range.0.is_empty() {
            self.color_range.preprocess()?;
        }
        Ok(())
    }
}

impl BarPlot {
    fn preprocess(&mut self, dataset: &DatasetSpecs) -> Result<()> {
        if let Some(color_definition) = &mut self.color {
            color_definition.preprocess()?;
        }
        self.aux_domain_columns.preprocess(dataset)
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RenderPlotSpec {
    #[serde(default, rename = "spec")]
    pub schema: Option<String>,
    #[serde(default, rename = "spec-path")]
    pub schema_path: Option<String>,
}

impl RenderPlotSpec {
    /// Reads schema for RenderPlotSpec from path and saves it under the schema attribute
    pub fn read_schema(&mut self) -> Result<()> {
        if let Some(path) = self.schema_path.as_ref() {
            let mut file =
                File::open(path).with_context(|| format!("Could not read file {path:?}"))?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            self.schema = Some(contents);
        }
        Ok(())
    }
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RenderHtmlSpec {
    pub script_path: String,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct RenderImgSpec {
    pub path: String,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct LinkSpec {
    #[serde(default)]
    pub column: String,
    #[serde(default)]
    pub view: Option<String>,
    #[serde(default)]
    pub table_row: Option<String>,
    #[serde(default)]
    pub optional: bool,
}

impl LinkSpec {
    fn validate(&self, name: String) -> Result<()> {
        if self.view.is_none() && self.table_row.is_none() {
            bail!(ConfigError::IncompleteLinkSpecification { name })
        }
        Ok(())
    }

    /// Returns the view which is linked to
    pub(crate) fn links_to_view(&self, name: String) -> Result<String> {
        if let Some(view) = &self.view {
            Ok(view.to_string())
        } else if let Some(table_row) = &self.table_row {
            let (view, _) = table_row.split_once('/').unwrap();
            Ok(view.to_string())
        } else {
            bail!(ConfigError::IncompleteLinkSpecification { name })
        }
    }
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CustomPlot {
    #[serde(default, rename = "data")]
    pub plot_data: String,
    #[serde(default, rename = "spec")]
    pub schema: Option<String>,
    #[serde(default, rename = "spec-path")]
    pub schema_path: Option<String>,
    #[serde(default)]
    pub vega_controls: bool,
    #[serde(default)]
    pub legend: bool,
}

impl CustomPlot {
    /// Reads schema for CustomPlot from path and saves it under the schema attribute
    pub fn read_schema(&mut self) -> Result<()> {
        if let Some(path) = self.schema_path.as_ref() {
            let mut file =
                File::open(path).with_context(|| format!("Could not read file {path:?}"))?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            self.schema = Some(contents);
        }
        Ok(())
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PlotSpec {
    #[serde(rename = "ticks")]
    pub tick_plot: Option<TickPlot>,
    pub heatmap: Option<Heatmap>,
    #[serde(rename = "bars")]
    pub bar_plot: Option<BarPlot>,
    #[serde(default)]
    pub pills: Option<PillsSpec>,
    #[serde(rename = "bubbles")]
    pub bubble_plot: Option<BubblePlot>,
}

impl PlotSpec {
    pub fn heatmap(scale_type: ScaleType, color_scheme: String, color_range: ColorRange) -> Self {
        PlotSpec {
            tick_plot: None,
            heatmap: Some(Heatmap {
                vega_type: None,
                scale_type,
                clamp: default_clamp(),
                color_scheme,
                color_range,
                domain: None,
                domain_mid: None,
                aux_domain_columns: AuxDomainColumns(None),
                custom_content: None,
                legend: None,
            }),
            bar_plot: None,
            pills: None,
            bubble_plot: None,
        }
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PillsSpec {
    #[serde(default = "default_pill_separator")]
    pub separator: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color_scheme: String,
    #[serde(
        default,
        rename = "range",
        skip_serializing_if = "ColorRange::is_empty"
    )]
    pub color_range: ColorRange,
    #[serde(default)]
    pub domain: Option<Vec<String>>,
    #[serde(default)]
    pub ellipsis: Option<u32>,
    #[serde(default)]
    pub merge: bool,
    #[serde(default, skip_serializing_if = "AuxDomainColumns::is_none")]
    pub aux_domain_columns: AuxDomainColumns,
    #[serde(default)]
    pub legend: Option<LegendSpec>,
}

fn default_pill_separator() -> String {
    String::from(",")
}

impl PillsSpec {
    fn preprocess(&mut self, dataset: &DatasetSpecs, title: &str) -> Result<()> {
        self.aux_domain_columns.preprocess(dataset)?;
        let domain_columns = if let Some(aux) = &self.aux_domain_columns.0 {
            let mut columns = aux.clone();
            columns.push(title.to_string());
            columns
        } else {
            vec![title.to_string()]
        };
        if self.domain.is_none() {
            let domain = domain_columns
                .iter()
                .flat_map(|column| {
                    let index = column_position(column, dataset).unwrap_or_else(|_| {
                        panic!("Column {column} not found when calculating domain for {title}.")
                    });
                    dataset
                        .records()
                        .unwrap()
                        .flat_map(|record| {
                            record
                                .get(index)
                                .unwrap()
                                .split(&self.separator)
                                .map(|s| s.trim().to_string())
                                .collect_vec()
                        })
                        .unique()
                        .sorted_by(|a, b| a.cmp(b))
                        .collect_vec()
                })
                .unique()
                .collect_vec();
            self.domain = Some(domain);
        }
        if !self.color_range.0.is_empty() {
            self.color_range.preprocess()?;
        }
        Ok(())
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct BubblePlot {
    #[serde(default, rename = "scale")]
    pub scale_type: ScaleType,
    #[serde(default)]
    pub domain: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "AuxDomainColumns::is_none")]
    pub aux_domain_columns: AuxDomainColumns,
    #[serde(default)]
    pub color: Option<ColorDefinition>,
}

impl BubblePlot {
    fn preprocess(&mut self, dataset: &DatasetSpecs) -> Result<()> {
        if let Some(color_definition) = &mut self.color {
            color_definition.preprocess()?;
        }
        self.aux_domain_columns.preprocess(dataset)
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct TickPlot {
    #[serde(default, rename = "scale")]
    pub scale_type: ScaleType,
    #[serde(default)]
    pub domain: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "AuxDomainColumns::is_none")]
    pub aux_domain_columns: AuxDomainColumns,
    #[serde(default)]
    pub color: Option<ColorDefinition>,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct ColorDefinition {
    #[serde(default, rename = "scale")]
    pub scale_type: ScaleType,
    #[serde(
        default,
        rename = "range",
        skip_serializing_if = "ColorRange::is_empty"
    )]
    pub color_range: ColorRange,
    #[serde(default)]
    pub domain: Option<Vec<String>>,
    #[serde(default)]
    pub domain_mid: Option<f32>,
}

impl ColorDefinition {
    fn preprocess(&mut self) -> Result<()> {
        self.color_range.preprocess()
    }
}

fn default_clamp() -> bool {
    true
}

fn is_default_flag(value: &Option<bool>) -> bool {
    !matches!(value, Some(true))
}

fn is_default_precision(value: &Option<u32>) -> bool {
    value.is_none() || *value == Some(default_precision())
}

fn is_default_display_mode(value: &Option<DisplayMode>) -> bool {
    value.is_none() || matches!(value, Some(DisplayMode::Normal))
}

fn is_default_clamp(value: &bool) -> bool {
    *value == default_clamp()
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_default_header_size(value: &usize) -> bool {
    *value == default_header_size()
}

fn is_default_page_size(value: &usize) -> bool {
    *value == default_page_size()
}

fn is_default_in_memory_rows(value: &usize) -> bool {
    *value == default_single_page_threshold()
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Heatmap {
    #[serde(default, rename = "type")]
    pub vega_type: Option<VegaType>,
    #[serde(default, rename = "scale")]
    pub scale_type: ScaleType,
    #[serde(default = "default_clamp", skip_serializing_if = "is_default_clamp")]
    pub clamp: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color_scheme: String,
    #[serde(
        default,
        rename = "range",
        skip_serializing_if = "ColorRange::is_empty"
    )]
    pub color_range: ColorRange,
    #[serde(default)]
    pub domain: Option<Vec<String>>,
    #[serde(default)]
    pub domain_mid: Option<f32>,
    #[serde(default, skip_serializing_if = "AuxDomainColumns::is_none")]
    pub aux_domain_columns: AuxDomainColumns,
    #[serde(default)]
    pub custom_content: Option<String>,
    #[serde(default)]
    pub legend: Option<LegendSpec>,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq, Default)]
pub struct LegendSpec {
    pub title: String,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq, Default)]
pub struct ColorRange(pub Vec<Color>);

impl ColorRange {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn preprocess(&mut self) -> Result<()> {
        self.0.iter_mut().try_for_each(|color| color.preprocess())
    }
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct Color(pub String);

impl Color {
    fn preprocess(&mut self) -> Result<()> {
        if let Some(hex) = COLOR_MAPPING.get(self.0.as_str()) {
            self.0 = hex.to_string()
        }
        Ok(())
    }
}

static COLOR_MAPPING: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert("red", "#d62728");
    m.insert("blue", "#1f77b4");
    m.insert("yellow", "#eeca3b");
    m.insert("green", "#2ca02c");
    m.insert("purple", "#9467bd");
    m.insert("orange", "#ff7f0e");
    m.insert("pink", "#e377c2");
    m.insert("black", "#000000");
    m.insert("white", "#ffffff");
    m.insert("gray", "#7f7f7f");
    m.insert("grey", "#7f7f7f");
    m.insert("brown", "#8c564b");
    m.insert("olive", "#bcbd22");
    m.insert("cyan", "#17becf");
    m.insert("lime", "#98df8a");
    m.insert("magenta", "#ff9896");
    m
});

const CATEGORICAL_SCHEMES: [&str; 15] = [
    "accent",
    "category10",
    "category20",
    "category20b",
    "category20c",
    "dark2",
    "observable10",
    "paired",
    "pastel1",
    "pastel2",
    "set1",
    "set2",
    "set3",
    "tableau10",
    "tableau20",
];

fn is_categorical_scheme(scheme: &str) -> bool {
    CATEGORICAL_SCHEMES.contains(&scheme.to_lowercase().as_str())
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum SequentialScheme {
    Blues,
    Greens,
    Greys,
    Oranges,
    Purples,
    Reds,
    Viridis,
    Inferno,
    Magma,
    Plasma,
    Cividis,
    Turbo,
    Rainbow,
    Sinebow,
    Spectral,
    Warm,
    Cool,
}

impl FromStr for SequentialScheme {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "blues" => Ok(Self::Blues),
            "greens" => Ok(Self::Greens),
            "greys" => Ok(Self::Greys),
            "oranges" => Ok(Self::Oranges),
            "purples" => Ok(Self::Purples),
            "reds" => Ok(Self::Reds),
            "viridis" => Ok(Self::Viridis),
            "inferno" => Ok(Self::Inferno),
            "magma" => Ok(Self::Magma),
            "plasma" => Ok(Self::Plasma),
            "cividis" => Ok(Self::Cividis),
            "turbo" => Ok(Self::Turbo),
            "rainbow" => Ok(Self::Rainbow),
            "sinebow" => Ok(Self::Sinebow),
            "spectral" => Ok(Self::Spectral),
            "warm" => Ok(Self::Warm),
            "cool" => Ok(Self::Cool),
            _ => Err(()),
        }
    }
}

impl fmt::Display for SequentialScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SequentialScheme::Blues => "blues",
            SequentialScheme::Greens => "greens",
            SequentialScheme::Greys => "greys",
            SequentialScheme::Oranges => "oranges",
            SequentialScheme::Purples => "purples",
            SequentialScheme::Reds => "reds",
            SequentialScheme::Viridis => "viridis",
            SequentialScheme::Inferno => "inferno",
            SequentialScheme::Magma => "magma",
            SequentialScheme::Plasma => "plasma",
            SequentialScheme::Cividis => "cividis",
            SequentialScheme::Turbo => "turbo",
            SequentialScheme::Rainbow => "rainbow",
            SequentialScheme::Sinebow => "sinebow",
            SequentialScheme::Spectral => "spectral",
            SequentialScheme::Warm => "warm",
            SequentialScheme::Cool => "cool",
        };
        write!(f, "{s}")
    }
}

impl SequentialScheme {
    pub fn all() -> &'static [SequentialScheme] {
        &[
            SequentialScheme::Blues,
            SequentialScheme::Greens,
            SequentialScheme::Greys,
            SequentialScheme::Oranges,
            SequentialScheme::Purples,
            SequentialScheme::Reds,
            SequentialScheme::Viridis,
            SequentialScheme::Inferno,
            SequentialScheme::Magma,
            SequentialScheme::Plasma,
            SequentialScheme::Cividis,
            SequentialScheme::Turbo,
            SequentialScheme::Rainbow,
            SequentialScheme::Sinebow,
            SequentialScheme::Spectral,
            SequentialScheme::Warm,
            SequentialScheme::Cool,
        ]
    }
}

#[skip_serializing_none]
#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct BarPlot {
    #[serde(default, rename = "scale")]
    pub scale_type: ScaleType,
    #[serde(default)]
    pub domain: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "AuxDomainColumns::is_none")]
    pub aux_domain_columns: AuxDomainColumns,
    #[serde(default)]
    pub color: Option<ColorDefinition>,
}

#[derive(JsonSchema, Default, Deserialize, Serialize, Debug, Clone, PartialEq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum ScaleType {
    Linear,
    Pow,
    Sqrt,
    SymLog,
    Log,
    Time,
    Utc,
    Ordinal,
    Nominal,
    Band,
    Point,
    #[default]
    None,
}

#[derive(JsonSchema, Deserialize, Serialize, Debug, Clone, PartialEq, Copy)]
#[serde(rename_all = "lowercase")]
pub enum VegaType {
    Nominal,
    Ordinal,
    Quantitative,
    None,
}

impl ScaleType {
    pub fn is_quantitative(&self) -> bool {
        matches!(
            self,
            ScaleType::Linear
                | ScaleType::Pow
                | ScaleType::Sqrt
                | ScaleType::SymLog
                | ScaleType::Log
        )
    }

    pub fn preprocess(&mut self) {
        if self == &ScaleType::Nominal {
            *self = ScaleType::Ordinal;
        }
    }
}

#[derive(JsonSchema, Default, Deserialize, Serialize, Debug, Clone, PartialEq, Eq)]
pub struct AuxDomainColumns(pub Option<Vec<String>>);

impl AuxDomainColumns {
    fn is_none(&self) -> bool {
        self.0.is_none()
    }

    fn preprocess(&mut self, dataset: &DatasetSpecs) -> Result<()> {
        let mut reader = dataset.reader()?;
        let headers = reader.headers()?;
        let mut new_tick_plot_aux_domain_columns = Vec::new();
        if let Some(columns) = &self.0 {
            for column in columns {
                if REGEX_RE.is_match(column).unwrap() {
                    let pattern = get_first_match_group(&REGEX_RE, column);
                    let regex = Regex::new(&pattern)
                        .context(format!("Failed to parse provided column regex {column}."))?;
                    for header in headers
                        .iter()
                        .filter(|header| regex.is_match(header).unwrap())
                    {
                        new_tick_plot_aux_domain_columns.push(header.to_string());
                    }
                } else if RANGE_RE.is_match(column).unwrap() {
                    let group = get_first_match_group(&RANGE_RE, column);
                    let range = group.split_once(',').unwrap();
                    let from = usize::from_str(range.0)?;
                    let to = usize::from_str(range.1)?;
                    for index in from..to {
                        new_tick_plot_aux_domain_columns.push(
                            headers
                                .get(index)
                                .context(
                                    "Failed to apply given range {range} for aux-domain-columns.",
                                )
                                .unwrap()
                                .to_string(),
                        );
                    }
                } else {
                    new_tick_plot_aux_domain_columns.push(column.to_string());
                }
            }
        }
        self.0 = Some(new_tick_plot_aux_domain_columns);
        Ok(())
    }
}

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("The {field} of column {column:?} in view {view:?} is not a valid JavaScript function. Please provide a function such as `function(value, row) {{ return value; }}`.")]
    InvalidJavascriptFunction {
        view: String,
        column: String,
        field: String,
    },
    #[error("The link-to-url definition of column {column:?} in view {view:?} does not define any URL. Please provide at least one named link with a url.")]
    LinkToUrlMissingUrl { view: String, column: String },
    #[error("The custom-plot spec of column {column:?} in view {view:?} is not valid JSON. Please provide a valid Vega-Lite specification.")]
    InvalidCustomPlotSpec { view: String, column: String },
    #[error("The custom-plot of column {column:?} in view {view:?} misses a data function. Please provide a function that returns the data of the plot via `data`.")]
    CustomPlotMissingData { view: String, column: String },
    #[error("The render-plot spec of view {view:?} is not valid JSON. Please provide a valid Vega-Lite specification.")]
    InvalidRenderPlotSpec { view: String },
    #[error("The custom-plot of column {column:?} in view {view:?} misses a spec. Please provide a Vega-Lite specification via `spec` or `spec-path`.")]
    CustomPlotMissingSpec { view: String, column: String },
    #[error("The render-plot of view {view:?} misses a spec. Please provide a Vega-Lite specification via `spec` or `spec-path`.")]
    RenderPlotMissingSpec { view: String },
    #[error("View {view:?} has a page-size of 0. Please use a page-size of at least 1.")]
    InvalidPageSize { view: String },
    #[error("Dataset {dataset:?} is configured with 0 header rows. Please use at least 1 header row for the column names.")]
    NoHeaderRows { dataset: String },
    #[error("Could not find column with index {index:?} under path {table_path:?} with only {header_length:?} columns.")]
    IndexTooLarge {
        index: usize,
        header_length: usize,
        table_path: PathBuf,
    },
    #[error("Column {column:?} under path {table_path:?} seems to have multiple definitions. Please check your config file.")]
    DuplicateColumn { column: String, table_path: PathBuf },
    #[error("View {view:?} is missing dataset property.")]
    MissingDatasetProperty { view: String },
    #[error("Could not find dataset named {dataset:?} in given config.")]
    MissingDataset { dataset: String },
    #[error("Dataset {dataset:?} at path {path:?} is configured with {header_rows} header rows but the file only contains {lines} line(s). Please provide a file with at least {header_rows} rows or reduce the number of configured header rows.")]
    NotEnoughHeaderRows {
        dataset: String,
        path: PathBuf,
        header_rows: usize,
        lines: usize,
    },
    #[error("Could not find default view named {view:?} in given config.")]
    MissingDefaultView { view: String },
    #[error("View name {view:?} cannot be used as a directory name in the report. Please use a name without path separators like \"/\".")]
    InvalidViewName { view: String },
    #[error("Heatmap definition for column {column:?} misses a scale. Please provide a scale in the heatmap configuration.")]
    HeatmapMissingScale { column: String },
    #[error("Column {column:?} in dataset at {path:?} is configured with a quantitative scale (e.g. a heatmap), but does not contain any numeric values to derive a domain from. Please provide numeric values for this column, set an explicit domain, or use an ordinal scale.")]
    NonNumericQuantitativeColumn { column: String, path: PathBuf },
    #[error("Heatmap definition for column {column:?} of view {view:?} misses a color scheme or color range. Please provide either a color scheme or a color range in the heatmap configuration.")]
    HeatmapMissingColorDefinition { view: String, column: String },
    #[error("Pills definition for column {column:?} of view {view:?} misses a color scheme or color range. Please provide either a color scheme or a color range in the pills configuration.")]
    PillsMissingColorDefinition { view: String, column: String },
    #[error("View {view:?} consists of a configuration with render-plot and render-table present while only one should be present. If you want both please define two separate views.")]
    PlotAndTablePresentConfiguration { view: String },
    #[error("Found conflicting render-table configuration for column {column:?} of view {view:?}. The conflicting configuration are {conflict:?}.")]
    ConflictingConfiguration {
        view: String,
        column: String,
        conflict: Vec<String>,
    },
    #[error("Given domain for column {column:?} of view {view:?} does not fit value {value:?}.")]
    ValueOutsideDomain {
        view: String,
        column: String,
        value: f32,
    },
    #[error("Given argument mid-domain for domain for column {column:?} of view {view:?} requires the dataset to only include numerical values in column {column:?}.")]
    WrongColumnTypeMidDomain { view: String, column: String },
    #[error("Given domain for column {column:?} of view {view:?} does not allow usage with mid-domain. Please use a domain length of 2.")]
    WrongDomainLengthWithMidDomain { view: String, column: String },
    #[error("Given range for column {column:?} of view {view:?} with specified domain-mid must be of length 3.")]
    WrongRangeLengthWithMidDomain { view: String, column: String },
    #[error(
        "Given domain for column {column:?} of view {view:?} with scale type log cannot include 0."
    )]
    LogScaleDomainIncludesZero { view: String, column: String },
    #[error(
    "Given color-scheme {scheme:?} for column {column:?} of view {view:?} is not supported. Available options are: {options:?}"
    )]
    UnsupportedColorScheme {
        view: String,
        column: String,
        scheme: String,
        options: Vec<String>,
    },
    #[error("Given color-scheme {scheme:?} for header row {row:?} of view {view:?} is not supported. Available options are: {options:?}")]
    UnsupportedHeaderColorScheme {
        view: String,
        row: u32,
        scheme: String,
        options: Vec<String>,
    },
    #[error(
    "Given value for column {column:?} of view {view:?} with scale type log cannot include value {value:?}."
    )]
    LogScaleIncludesZero {
        view: String,
        column: String,
        value: f32,
    },
    #[error(
        "Linkout {link:?} refers to column {column:?}, which does not exist in its dataset {dataset:?} ({path}). A linkout's `column` must name a column of that same dataset."
    )]
    MissingLinkoutColumn {
        column: String,
        dataset: String,
        path: String,
        link: String,
    },
    #[error("Could not find column named '{column}' in the dataset that is used by view {view}. Available columns are: {columns}")]
    MissingColumn {
        column: String,
        view: String,
        columns: String,
    },
    #[error(
        "Could not find view named {view:?} in given config that is referred to with {link:?}."
    )]
    LinkToMissingView { view: String, link: String },
    #[error(
        "Linkout {link:?} points to table-row {table_row:?}, which is not of the form view/column."
    )]
    InvalidTableRow { table_row: String, link: String },
    #[error("Linkout {link:?} points to rows of view {view:?}, which has no dataset.")]
    LinkToViewWithoutDataset { view: String, link: String },
    #[error("Linkout {link:?} points to column {column:?} of view {view:?}, which does not exist in that view's dataset ({path}).")]
    LinkToMissingColumn {
        view: String,
        column: String,
        path: String,
        link: String,
    },
    #[error("Cannot customize the first header row of view {view:?} in given config. Please start customizing additional headers at index 1.")]
    HeadersFirstColumnCustomized { view: String },
    #[error("View {view:?} customizes header row {row}, but its dataset has {} additional header row(s) besides the column names (header row 0). Customizing header row {row} requires setting headers: {} for the dataset.", .header_rows - 1, .row + 1)]
    MissingHeaderRow {
        view: String,
        row: u32,
        header_rows: usize,
    },
    #[error("Given config file is empty. Consider adding a valid configuration.")]
    EmptyConfigFile,
    #[error("Given linkout definition {name} is incomplete and must either specify a view or a table_row.")]
    IncompleteLinkSpecification { name: String },
}

#[cfg(test)]
mod tests {
    use crate::render::portable::DatasetError;
    use crate::spec::{
        default_links, default_page_size, default_precision, default_render_table,
        default_single_page_threshold, AuxDomainColumns, ColorRange, ConfigError, DatasetSpecs,
        DisplayMode, HeaderDisplayMode, HeaderSpecs, Heatmap, ItemSpecs, ItemsSpec, LinkSpec,
        LinkToUrlSpec, LinkToUrlSpecEntry, PlotSpec, RenderColumnSpec, RenderHtmlSpec,
        RenderPlotSpec, RenderTableSpecs, ScaleType, TickPlot,
    };
    use std::collections::HashMap;
    use std::io::Write;
    use std::path::PathBuf;

    #[test]
    fn test_default_separator() {
        for (path, expected) in [
            ("data.csv", ','),
            ("data.tsv", '\t'),
            ("data.csv.gz", ','),
            ("data.tsv.gz", '\t'),
            ("data.parquet", ','),
        ] {
            let dataset = DatasetSpecs {
                path: PathBuf::from(path),
                ..Default::default()
            };
            assert_eq!(dataset.default_separator().unwrap(), expected);
        }
    }

    #[test]
    fn test_table_config_deserialization() {
        let expected_render_columns = RenderColumnSpec {
            precision: None,
            optional: None,
            custom: None,
            custom_path: None,
            display_mode: None,
            link_to_url: Some(LinkToUrlSpec {
                custom_content: None,
                entries: HashMap::from([(
                    "Rust".to_string(),
                    LinkToUrlSpecEntry {
                        url: "https://www.rust-lang.org".to_string(),
                        new_window: true,
                        url_encode: true,
                    },
                )]),
            }),
            plot: None,
            custom_plot: None,
            ellipsis: None,
            plot_view_legend: None,
            label: None,
            spell: None,
        };

        let expected_dataset_spec = DatasetSpecs {
            path: PathBuf::from("test.tsv"),
            separator: char::default(),
            header_rows: 1,
            links: default_links(),
            offer_excel: false,
        };

        let expected_table_spec = ItemSpecs {
            hidden: false,
            narrow: false,
            dataset: Some("table-a".to_string()),
            datasets: None,
            page_size: 100,
            single_page_page_size: 0,
            description: None,
            render_table: Some(RenderTableSpecs {
                columns: HashMap::from([("x".to_string(), expected_render_columns)]),
                additional_columns: None,
                headers: None,
            }),
            render_plot: None,
            render_html: None,
            render_img: None,
            max_in_memory_rows: None,
            spell: None,
        };

        let expected_config = ItemsSpec {
            datasets: HashMap::from([("table-a".to_string(), expected_dataset_spec)]),
            default_view: None,
            max_in_memory_rows: 20000,
            views: HashMap::from([("table-a".to_string(), expected_table_spec)]),
            report_name: "my_report".to_string(),
            aux_libraries: None,
            webview_controls: false,
        };

        let raw_config = r#"
    name: my_report
    datasets:
        table-a:
            path: test.tsv
    views:
        table-a:
            dataset: table-a
            page-size: 100
            render-table:
                columns:
                    x:
                        link-to-url:
                            Rust:
                                url: https://www.rust-lang.org
    "#;

        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert_eq!(config, expected_config);
    }

    #[test]
    fn test_plot_config_deserialization() {
        let expected_render_plot = RenderPlotSpec {
            schema: Some(
                "{'$schema': 'https://vega.github.io/schema/vega-lite/v5.json'}\n".to_string(),
            ),
            schema_path: None,
        };

        let expected_links = HashMap::from([(
            "my-link".to_string(),
            LinkSpec {
                column: "test".to_string(),
                view: Some("other-table".to_string()),
                table_row: None,
                optional: false,
            },
        )]);

        let expected_dataset_spec = DatasetSpecs {
            path: PathBuf::from("test.tsv"),
            separator: char::default(),
            header_rows: 1,
            links: Some(expected_links),
            offer_excel: false,
        };

        let expected_item_spec = ItemSpecs {
            hidden: false,
            narrow: false,
            dataset: Some("table-a".to_string()),
            datasets: None,
            page_size: default_page_size(),
            single_page_page_size: 0,
            description: Some("my table".parse().unwrap()),
            render_table: default_render_table(),
            render_plot: Some(expected_render_plot),
            render_html: None,
            render_img: None,
            max_in_memory_rows: None,
            spell: None,
        };

        let expected_config = ItemsSpec {
            datasets: HashMap::from([("table-a".to_string(), expected_dataset_spec)]),
            default_view: Some("table-a".to_string()),
            max_in_memory_rows: 20000,
            views: HashMap::from([("plot-a".to_string(), expected_item_spec)]),
            report_name: "".to_string(),
            aux_libraries: None,
            webview_controls: false,
        };

        let raw_config = r#"
            datasets:
                table-a:
                    path: test.tsv
                    links:
                        my-link:
                            column: test
                            view: other-table
            default-view: table-a
            views:
                plot-a:
                    dataset: table-a
                    desc: "my table"
                    render-plot:
                        spec: |
                            {'$schema': 'https://vega.github.io/schema/vega-lite/v5.json'}
            "#;

        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert_eq!(config, expected_config);
    }

    #[test]
    fn test_html_config_deserialization() {
        let expected_render_html = RenderHtmlSpec {
            script_path: "my-script.js".to_string(),
        };

        let expected_dataset_spec = DatasetSpecs {
            path: PathBuf::from("test.tsv"),
            separator: char::default(),
            header_rows: 1,
            links: Some(HashMap::from([])),
            offer_excel: false,
        };

        let expected_item_spec = ItemSpecs {
            hidden: false,
            narrow: false,
            dataset: Some("table-a".to_string()),
            datasets: None,
            page_size: default_page_size(),
            single_page_page_size: 0,
            description: Some("my table".parse().unwrap()),
            render_table: default_render_table(),
            render_plot: None,
            render_html: Some(expected_render_html),
            render_img: None,
            max_in_memory_rows: None,
            spell: None,
        };

        let expected_config = ItemsSpec {
            datasets: HashMap::from([("table-a".to_string(), expected_dataset_spec)]),
            default_view: None,
            max_in_memory_rows: 20000,
            views: HashMap::from([("plot-a".to_string(), expected_item_spec)]),
            report_name: "".to_string(),
            aux_libraries: Some(Vec::from(["https://cdnjs.org/d3.js".to_string()])),
            webview_controls: false,
        };

        let raw_config = r#"
            datasets:
                table-a:
                    path: test.tsv
            views:
                plot-a:
                    dataset: table-a
                    desc: "my table"
                    render-html:
                        script-path: my-script.js
            aux-libraries:
                - https://cdnjs.org/d3.js
            "#;

        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert_eq!(config, expected_config);
    }

    #[test]
    fn test_additional_header_config_deserialization() {
        let expected_item_spec = ItemSpecs {
            hidden: false,
            narrow: false,
            dataset: Some("table-a".to_string()),
            datasets: None,
            page_size: default_page_size(),
            single_page_page_size: 0,
            description: None,
            render_table: Some(RenderTableSpecs {
                columns: Default::default(),
                additional_columns: None,
                headers: Some(HashMap::from([(
                    1_u32,
                    HeaderSpecs {
                        label: Some("my header".to_string()),
                        plot: Some(PlotSpec {
                            bubble_plot: None,
                            tick_plot: None,
                            heatmap: Some(Heatmap {
                                vega_type: None,
                                scale_type: ScaleType::Ordinal,
                                clamp: true,
                                color_scheme: "category20".to_string(),
                                color_range: ColorRange(vec![]),
                                domain: None,
                                domain_mid: None,
                                aux_domain_columns: Default::default(),
                                custom_content: None,
                                legend: None,
                            }),
                            bar_plot: None,
                            pills: None,
                        }),
                        display_mode: HeaderDisplayMode::Normal,
                        ellipsis: None,
                    },
                )])),
            }),
            render_plot: None,
            render_html: None,
            render_img: None,
            max_in_memory_rows: None,
            spell: None,
        };

        let expected_config = ItemsSpec {
            datasets: HashMap::from([(
                "table-a".to_string(),
                DatasetSpecs {
                    path: PathBuf::from("test.tsv"),
                    separator: char::default(),
                    header_rows: 2,
                    links: Some(HashMap::from([])),
                    offer_excel: false,
                },
            )]),
            default_view: None,
            max_in_memory_rows: 20000,
            views: HashMap::from([("plot-a".to_string(), expected_item_spec)]),
            report_name: "".to_string(),
            aux_libraries: None,
            webview_controls: false,
        };

        let raw_config = r#"
            datasets:
                table-a:
                    headers: 2
                    path: test.tsv
            views:
                plot-a:
                    dataset: table-a
                    render-table:
                        headers:
                            1:
                                label: my header
                                plot:
                                    heatmap:
                                        scale: ordinal
                                        color-scheme: category20
            "#;

        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert_eq!(config, expected_config);
    }

    fn validation_error(raw_config: &str) -> anyhow::Error {
        let mut config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        config
            .preprocess()
            .and_then(|()| config.validate())
            .unwrap_err()
    }

    macro_rules! assert_config_error {
        ($raw_config:expr, $variant:ident) => {
            assert!(matches!(
                validation_error($raw_config).downcast().unwrap(),
                ConfigError::$variant { .. }
            ))
        };
    }

    #[test]
    fn test_valid_config_validation() {
        let config = ItemsSpec::from_file(".examples/example.datavzrd.yaml").unwrap();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_view_spell_keeps_view_settings() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    hidden: true
                    page-size: 50
                    spell:
                        url: tests/spells/table.spell.yaml
            "#;
        let mut config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        config.preprocess().unwrap();
        let view = &config.views["table-a"];
        assert!(view.hidden);
        assert_eq!(view.single_page_page_size, 50);
        assert!(view.render_table.is_some());
    }

    #[test]
    fn test_ordinal_heatmap_on_numeric_column_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            price:
                                plot:
                                    heatmap:
                                        type: ordinal
            "#;
        let mut config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        config.preprocess().unwrap();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_unsupported_categorical_color_scheme_config_validation() {
        for plot in [
            "heatmap: {scale: ordinal, color-scheme: catgeory20}",
            "pills: {color-scheme: catgeory20}",
        ] {
            let raw_config = format!(
                r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            first:
                                plot:
                                    {plot}
            "#
            );
            assert_config_error!(&raw_config, UnsupportedColorScheme);
        }
    }

    #[test]
    fn test_missing_dataset_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                plot-b:
                    dataset: table-b
            "#;
        assert!(validation_error(raw_config)
            .downcast::<DatasetError>()
            .is_ok());
    }

    #[test]
    fn test_not_enough_header_rows_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/only_header.csv
                    headers: 2
            views:
                d:
                    dataset: d
                    render-table:
                        columns:
                            gene: {}
            "#;
        assert_config_error!(raw_config, NotEnoughHeaderRows);
    }

    #[test]
    fn test_invalid_records_config_validation() {
        let mut data_file = tempfile::Builder::new().suffix(".csv").tempfile().unwrap();
        data_file.write_all(b"gene,value\nA,1\nB,2,3\n").unwrap();
        let raw_config = format!(
            r#"
            datasets:
                d:
                    path: {}
            views:
                d:
                    dataset: d
            "#,
            data_file.path().display()
        );
        assert!(validation_error(&raw_config)
            .to_string()
            .contains("has a different number of fields (3) than the header (2)"));
    }

    #[test]
    fn test_non_numeric_quantitative_column_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/null_column.csv
            views:
                d:
                    dataset: d
                    render-table:
                        columns:
                            score:
                                plot:
                                    heatmap:
                                        scale: linear
                                        color-scheme: viridis
            "#;
        assert_config_error!(raw_config, NonNumericQuantitativeColumn);
    }

    #[test]
    fn test_custom_plot_missing_data_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-table:
                        add-columns:
                            extra:
                                value: |
                                    function(row) { return 1; }
                                custom-plot:
                                    spec: |
                                        {"mark": "bar"}
            "#;
        assert_config_error!(raw_config, CustomPlotMissingData);
    }

    #[test]
    fn test_invalid_render_plot_spec_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-plot:
                        spec: |
                            {"mark": "point",
            "#;
        assert_config_error!(raw_config, InvalidRenderPlotSpec);
    }

    #[test]
    fn test_missing_custom_plot_spec_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-table:
                        columns:
                            first:
                                custom-plot:
                                    data: function(value) { return [value]; }
            "#;
        assert_config_error!(raw_config, CustomPlotMissingSpec);
    }

    #[test]
    fn test_missing_render_plot_spec_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-plot: {}
            "#;
        assert_config_error!(raw_config, RenderPlotMissingSpec);
    }

    #[test]
    fn test_zero_page_size_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    page-size: 0
            "#;
        assert_config_error!(raw_config, InvalidPageSize);
    }

    #[test]
    fn test_zero_header_rows_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
                    headers: 0
            views:
                d:
                    dataset: d
            "#;
        assert_config_error!(raw_config, NoHeaderRows);
    }

    #[test]
    fn test_invalid_table_row_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
                    links:
                        self:
                            column: first
                            table-row: d
            views:
                d:
                    dataset: d
            "#;
        assert_config_error!(raw_config, InvalidTableRow);
    }

    #[test]
    fn test_link_to_view_without_dataset_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
                    links:
                        image:
                            column: first
                            table-row: image/first
            views:
                d:
                    dataset: d
                image:
                    render-img:
                        path: tests/data/uniform_datatypes.csv
            "#;
        assert_config_error!(raw_config, LinkToViewWithoutDataset);
    }

    #[test]
    fn test_empty_links() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
                    links:
            views:
                d:
                    dataset: d
            "#;
        let mut config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        config.preprocess().unwrap();
        assert_eq!(config.datasets["d"].links, default_links());
    }

    #[test]
    fn test_invalid_view_name_config_validation() {
        for view in ["a/b", "..", "."] {
            let raw_config = format!(
                r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                "{view}":
                    dataset: d
            "#
            );
            assert_config_error!(&raw_config, InvalidViewName);
        }
    }

    #[test]
    fn test_invalid_javascript_function_config_validation() {
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-table:
                        add-columns:
                            extra:
                                value: row.price * 2
            "#;
        assert_config_error!(raw_config, InvalidJavascriptFunction);
        let raw_config = r#"
            datasets:
                d:
                    path: tests/data/uniform_datatypes.csv
            views:
                d:
                    dataset: d
                    render-table:
                        columns:
                            price:
                                plot:
                                    heatmap:
                                        scale: linear
                                        color-scheme: viridis
                                        custom-content: value * 2
            "#;
        assert_config_error!(raw_config, InvalidJavascriptFunction);
    }

    #[test]
    fn test_missing_default_view_config_validation() {
        let raw_config = r#"
            default-view: table-b
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
            "#;
        assert_config_error!(raw_config, MissingDefaultView);
    }

    #[test]
    fn test_value_outside_domain_config_validation() {
        let raw_config = r#"
            datasets:
                oscars:
                    path: ".examples/data/oscars.csv"
                    separator: ","
            views:
                oscars:
                    dataset: oscars
                    render-table:
                        columns:
                            age:
                                plot:
                                    ticks:
                                        scale: linear
                                        domain:
                                            - 50
                                            - 60
            "#;
        assert_config_error!(raw_config, ValueOutsideDomain);
    }

    #[test]
    fn test_log_scale_includes_zero_config_validation() {
        let raw_config = r#"
            datasets:
                oscars:
                    path: ".examples/data/oscars.csv"
                    separator: ","
            views:
                oscars:
                    dataset: oscars
                    render-table:
                        columns:
                            age:
                                plot:
                                    ticks:
                                        scale: log
                                        domain:
                                            - 0
                                            - 100
            "#;
        assert_config_error!(raw_config, LogScaleDomainIncludesZero);
    }

    #[test]
    fn test_customize_first_header_row_view_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        headers:
                            0:
                                plot:
                                    heatmap:
                                        scale: ordinal
                                        color-scheme: category20
            "#;
        assert_config_error!(raw_config, HeadersFirstColumnCustomized);
    }

    #[test]
    fn test_customize_missing_header_row_view_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        headers:
                            1:
                                label: missing
            "#;
        assert_config_error!(raw_config, MissingHeaderRow);
    }

    #[test]
    fn test_missing_view_in_dataset_link_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: .examples/data/oscars.csv
                    links:
                        link to non existing view:
                            column: age
                            table-row: some-non-existent-view/some-column
            views:
                table-a:
                    dataset: table-a
            "#;
        assert_config_error!(raw_config, LinkToMissingView);
    }

    #[test]
    fn test_missing_column_in_dataset_link_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: .examples/data/oscars.csv
                    links:
                        link from non existing column:
                            column: non-existing-column
                            view: other-table-a
            views:
                table-a:
                    dataset: table-a
                other-table-a:
                    dataset: table-a
            "#;
        assert_config_error!(raw_config, MissingLinkoutColumn);
    }

    #[test]
    fn test_missing_column_in_linked_table_row_link_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: .examples/data/oscars.csv
                    links:
                        link to non existing column:
                            column: age
                            table-row: "other-table-a/non existing column"
            views:
                table-a:
                    dataset: table-a
                other-table-a:
                    dataset: table-a
            "#;
        assert_config_error!(raw_config, LinkToMissingColumn);
    }

    #[test]
    fn test_conflicting_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            price:
                                optional: false
                                plot:
                                    ticks:
                                        scale: linear
                                ellipsis: 25
            "#;
        assert_config_error!(raw_config, ConflictingConfiguration);
    }

    #[test]
    fn test_heatmap_with_link_to_url_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
                    separator: ","
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            first:
                                plot:
                                    heatmap:
                                        scale: ordinal
                                        color-scheme: tableau20
                                link-to-url:
                                    example:
                                        url: "https://example.com/{value}"
            "#;
        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_heatmap_with_ellipsis_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
                    separator: ","
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            first:
                                plot:
                                    heatmap:
                                        scale: ordinal
                                        color-scheme: tableau20
                                ellipsis: 5
            "#;
        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_pills_with_link_to_url_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
                    separator: ","
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            first:
                                plot:
                                    pills:
                                        separator: ","
                                        color-scheme: category20
                                link-to-url:
                                    example:
                                        url: "https://example.com/{pill-value}"
            "#;
        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_conflicting_plots_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
                    separator: ","
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            first:
                                plot:
                                    heatmap:
                                        scale: ordinal
                                        color-scheme: tableau20
                                    pills:
                                        separator: ","
                                        color-scheme: category20
            "#;
        assert_config_error!(raw_config, ConflictingConfiguration);
    }

    #[test]
    fn test_wrong_scale_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            some-column:
                                plot:
                                    heatmap:
                                        scale: inverse-quadruplic
            "#;
        let config = serde_yaml::from_str::<ItemSpecs>(raw_config).is_err();
        assert!(config);
    }

    #[test]
    fn test_plot_and_table_present_config_validation() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            x:
                                link-to-url:
                                    lmgtfy:
                                        url: "https://lmgtfy.app/?q=Is {name} in {movie}?"
                    render-plot:
                        spec-path: ".examples/specs/movies.vl.json"
            "#;
        assert_config_error!(raw_config, PlotAndTablePresentConfiguration);
    }

    #[test]
    fn test_unknown_keyword() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/uniform_datatypes.csv
            non-existing-keyword: 42
            views:
                table-a:
                    dataset: table-a
            "#;
        let err = serde_yaml::from_str::<ItemsSpec>(raw_config).unwrap_err();
        assert_eq!(err.to_string(), "unknown field `non-existing-keyword`, expected one of `name`, `datasets`, `default-view`, `max-in-memory-rows`, `views`, `aux-libraries`, `webview-controls` at line 5 column 13");
    }

    #[test]
    fn test_config_preprocessing() {
        let config = ItemsSpec::from_file(".examples/example.datavzrd.yaml").unwrap();
        let oscar_config = &config
            .views
            .get("oscars")
            .unwrap()
            .render_table
            .as_ref()
            .unwrap()
            .columns;
        let expected_render_column_spec = RenderColumnSpec {
            precision: Some(default_precision()),
            optional: Some(false),
            custom: None,
            custom_path: None,
            display_mode: Some(DisplayMode::Detail),
            link_to_url: None,
            plot: None,
            custom_plot: None,
            ellipsis: None,
            plot_view_legend: Some(false),
            label: None,
            spell: None,
        };
        let expected_render_column_spec_oscar_no = RenderColumnSpec {
            precision: Some(default_precision()),
            optional: Some(false),
            custom: None,
            custom_path: None,
            display_mode: Some(DisplayMode::Hidden),
            link_to_url: None,
            plot: None,
            custom_plot: None,
            ellipsis: None,
            plot_view_legend: Some(false),
            label: None,
            spell: None,
        };
        assert_eq!(
            oscar_config.get("oscar_no").unwrap().to_owned(),
            expected_render_column_spec_oscar_no
        );
        assert_eq!(
            oscar_config.get("birth_mo").unwrap().to_owned(),
            expected_render_column_spec
        );
        assert_eq!(
            oscar_config.get("birth_d").unwrap().to_owned(),
            expected_render_column_spec
        );
        assert_eq!(
            oscar_config.get("birth_y").unwrap().to_owned(),
            expected_render_column_spec
        );
    }

    #[test]
    fn unset_tick_plot_fields_are_omitted() {
        let plot = PlotSpec {
            tick_plot: Some(TickPlot {
                scale_type: ScaleType::Linear,
                domain: None,
                aux_domain_columns: AuxDomainColumns(None),
                color: None,
            }),
            heatmap: None,
            bar_plot: None,
            pills: None,
            bubble_plot: None,
        };
        let yaml = serde_yaml::to_string(&plot).unwrap();
        assert!(
            !yaml.contains("domain"),
            "unset domain should be omitted:\n{yaml}"
        );
        assert!(
            !yaml.contains("color"),
            "unset color should be omitted:\n{yaml}"
        );
    }

    #[test]
    fn test_aux_domain_columns_preprocessing() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: .examples/data/oscars.csv
                    separator: ","
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            age:
                                plot:
                                    ticks:
                                        scale: linear
                                        aux-domain-columns:
                                            - regex('birth_.+')
            "#;
        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        let mut item_specs = config.views.get("table-a").unwrap().clone();
        item_specs
            .preprocess_columns(
                config.datasets.get("table-a").unwrap(),
                default_single_page_threshold(),
            )
            .unwrap();
        let expected_ticks = TickPlot {
            scale_type: ScaleType::Linear,
            domain: None,
            aux_domain_columns: AuxDomainColumns(Some(vec![
                "birth_mo".to_string(),
                "birth_d".to_string(),
                "birth_y".to_string(),
            ])),
            color: None,
        };
        let expected_plot = PlotSpec {
            tick_plot: Some(expected_ticks),
            heatmap: None,
            bar_plot: None,
            pills: None,
            bubble_plot: None,
        };
        let expected_render_columns = RenderColumnSpec {
            optional: Some(false),
            precision: Some(default_precision()),
            label: None,
            custom: None,
            custom_path: None,
            display_mode: Some(DisplayMode::default()),
            link_to_url: None,
            plot: Some(expected_plot),
            custom_plot: None,
            ellipsis: None,
            plot_view_legend: Some(false),
            spell: None,
        };
        let expected_item_specs = ItemSpecs {
            hidden: false,
            narrow: false,
            dataset: Some("table-a".to_string()),
            datasets: None,
            page_size: 184_usize,
            single_page_page_size: default_page_size(),
            description: None,
            render_table: Some(RenderTableSpecs {
                columns: HashMap::from([
                    ("age".to_string(), expected_render_columns),
                    ("oscar_no".parse().unwrap(), Default::default()),
                    ("oscar_yr".parse().unwrap(), Default::default()),
                    ("award".parse().unwrap(), Default::default()),
                    ("name".parse().unwrap(), Default::default()),
                    ("movie".parse().unwrap(), Default::default()),
                    ("birth place".parse().unwrap(), Default::default()),
                    ("birth date".parse().unwrap(), Default::default()),
                    ("birth_mo".parse().unwrap(), Default::default()),
                    ("birth_d".parse().unwrap(), Default::default()),
                    ("birth_y".parse().unwrap(), Default::default()),
                    (
                        "overall_wins_and_overall_nominations".parse().unwrap(),
                        Default::default(),
                    ),
                ]),
                additional_columns: None,
                headers: None,
            }),
            render_plot: None,
            render_html: None,
            render_img: None,
            max_in_memory_rows: None,
            spell: None,
        };

        assert_eq!(item_specs, expected_item_specs);
    }

    #[test]
    fn test_dataset_size() {
        let config = ItemsSpec::from_file(".examples/example.datavzrd.yaml").unwrap();
        assert_eq!(config.datasets.get("movies").unwrap().size().unwrap(), 177);
    }

    #[test]
    fn test_dataset_size_with_json() {
        let dataset = DatasetSpecs {
            path: PathBuf::from("tests/data/uniform_datatypes.json"),
            separator: char::default(),
            header_rows: 1,
            links: None,
            offer_excel: false,
        };
        assert_eq!(dataset.size().unwrap(), 4);
    }

    #[test]
    fn test_dataset_empty() {
        let mut empty_dataset = DatasetSpecs {
            path: PathBuf::from("tests/data/empty_table.csv"),
            separator: char::default(),
            header_rows: 4,
            links: None,
            offer_excel: false,
        };
        empty_dataset.preprocess().unwrap();
        assert!(empty_dataset.is_empty().unwrap());
    }

    #[test]
    fn test_preprocess_columns_page_size_skips_additional_header_rows() {
        let raw_config = r#"
            datasets:
                table-a:
                    path: tests/data/additional_header_rows.csv
                    separator: ","
                    headers: 2
            views:
                table-a:
                    dataset: table-a
                    render-table:
                        columns:
                            sample:
                                display-mode: normal
            "#;
        let config: ItemsSpec = serde_yaml::from_str(raw_config).unwrap();
        let mut item_specs = config.views.get("table-a").unwrap().clone();
        item_specs
            .preprocess_columns(
                config.datasets.get("table-a").unwrap(),
                default_single_page_threshold(),
            )
            .unwrap();
        assert_eq!(item_specs.page_size, 3);
    }
}
