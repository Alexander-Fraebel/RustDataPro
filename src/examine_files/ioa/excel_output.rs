use crate::{
    data::{IoaData, IoaDataMap, Ksf, abstract_key::AbstractKey},
    examine_files::ioa::quick_file_name,
};
use anyhow::Result;
use egui::Key;
use rust_xlsxwriter::*;

const KEY_NAME_WIDTH: u32 = 100;
const IOA_DATA_NAME_WIDTH: u32 = 150;

fn write_excel_line<'a>(
    worksheet: &'a mut Worksheet,
    row: u32,
    name: &'static str,
    it: impl Iterator<Item = (&'a Key, &'a f32)>,
) -> Result<()> {
    let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();
    let num_format = Format::new()
        .set_align(FormatAlign::Center)
        .set_num_format("0.0%");
    worksheet.write_with_format(row, 0, name, &centered_bold)?;
    let mut col = 1;
    for (_, n) in it {
        worksheet.write_number_with_format(row, col, *n, &num_format)?;
        col += 1;
    }
    Ok(())
}

pub fn save_excel_workbook(
    ioa_data: &IoaData,
    file_stem: &str,
    merged_ksf: &Ksf,
    data: &IoaDataMap,
    interval_size: f32,
) -> Result<()> {
    let mut workbook = Workbook::new();

    if data.is_empty() {
        return Err(anyhow::anyhow!("no files loaded"));
    }

    if interval_size == 0.0 {
        return Err(anyhow::anyhow!("interval cannot be zero seconds"));
    }

    //////////////////
    // AVERAGE DATA //
    //////////////////
    let key_data = workbook.add_worksheet();
    key_data.set_name("Average")?;
    key_data.set_column_width_pixels(0, IOA_DATA_NAME_WIDTH)?;
    key_data.set_column_range_width_pixels(1, 36, KEY_NAME_WIDTH)?;

    let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();
    let percent_format = Format::new()
        .set_align(FormatAlign::Center)
        .set_num_format("0.0%");
    let centered = Format::new().set_align(FormatAlign::Center);

    let map = merged_ksf.create_map();

    let mut col = 1;
    let mut row = 1;
    for (k, _) in ioa_data.iter().filter(|k| k.0.is_single()) {
        key_data.write_with_format(
            0,
            col,
            format!("{}: {}", k, map.get(k).unwrap_or(&String::from("UNKNOWN"))),
            &centered_bold,
        )?;
        col += 1;
    }
    write_excel_line(
        key_data,
        row,
        "Exact Interval",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.exact)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Partial Interval",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.partial)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Interval",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.total)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Occurrence Interval",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.occurrence)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Nonoccurrence Interval",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.nonoccurrence)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Ratio of Counts",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.total_count)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Ratio of Durations",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.total_duration)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Overlap of Durations",
        ioa_data
            .iter_raw()
            .map(|interval| (interval.0, &interval.1.overlap_durations)),
    )?;

    ////////////////////////
    // SESSION BY SESSION //
    ////////////////////////
    let session_breakdown = workbook.add_worksheet();
    session_breakdown.set_name("Session By Session")?;
    session_breakdown.set_column_range_width_pixels(1, 36 * 8, 70)?;
    session_breakdown.set_freeze_panes(2, 1)?;

    session_breakdown.write_with_format(1, 0, "Session", &centered_bold)?;

    let mut col = 1;
    let mut row;
    for (k, _) in ioa_data.iter_raw() {
        row = 0;
        session_breakdown.merge_range(
            row,
            col,
            row,
            col + 6,
            &format!(
                "{}: {}",
                k.symbol_or_name(),
                map.get(&AbstractKey::Single(*k))
                    .unwrap_or(&String::from("UNKNOWN")),
            ),
            &centered_bold,
        )?;
        row += 1;
        session_breakdown.write_with_format(row, col, "EIA", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "PIA", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "TIA", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "OIA", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "NIA", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "ROC", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "ROD", &centered_bold)?;
        col += 1;
        session_breakdown.write_with_format(row, col, "OOD", &centered_bold)?;
        col += 1;
        col += 1;
    }

    row = 2;
    for (n, session) in data.iter_ioa_data() {
        col = 0;
        session_breakdown.write(row, col, *n)?;
        col += 1;

        for vs in session.values() {
            session_breakdown.write_with_format(row, col, vs.exact, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.partial, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.total, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.occurrence, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.nonoccurrence, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.total_count, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.total_duration, &percent_format)?;
            col += 1;
            session_breakdown.write_with_format(row, col, vs.overlap_durations, &percent_format)?;
            col += 1;
            col += 1;
        }
        row += 1;
    }

    /////////////////
    // DEFINITIONS //
    /////////////////

    let definitions = workbook.add_worksheet();
    definitions.set_name("Definitions")?;

    let mut row = 0;
    let mut col = 0;

    definitions.write(
        row,
        col,
        format!("For interval agreement calculation intervals of {} seconds were used and the reported value is the mean of the scores across each interval considered.",interval_size),
    )?;

    row += 3;
    col += 1;
    definitions.write(row, col, "EIA: Exact Interval Agreement. For each interval if both observers record the exact the same thing score 1, otherwise score 0.")?;
    row += 2;
    definitions.write(row, col, "PIA: Partial Interval Agreement. For each interval use the lower number recorded divided by the higher number recorded as the score (score 1 if both are zero).")?;
    row += 2;
    definitions.write(row, col, "TIA: Total Interval Agreement. For each interval if both observers recorded at least one response (or both recorded zero) score 1, otherwise score 0.")?;
    row += 2;
    definitions.write(row, col, "OIA: Occurrence Interval Agreement. As TIA but ignore intervals where NIETHER observer recorded an event.")?;
    row += 2;
    definitions.write(row, col, "NIA: Nonoccurrence Interval Agreement. As TIA but ignore intervals where BOTH observers recorded at least one event.")?;
    row += 2;
    definitions.write(
        row,
        col,
        "ROC: Ratio of Counts. Smaller count of keypresses divided by the larger count.",
    )?;
    row += 2;
    // definitions.write(
    //     row,
    //     col,
    //     "ROD: Ratio of Durations. Shorter duration divided by the longer duration.",
    // )?;
    // row += 2;
    definitions.write(
        row,
        col,
        "OOD: Overlap of Durations. Amount of time the key was active for BOTH files divided by the time the key was active in EITHER file.",
    )?;

    /////////////
    // SUMMARY //
    /////////////
    let summary = workbook.add_worksheet();
    summary.set_name("Summary")?;
    summary.set_column_width_pixels(0, 150)?;

    let mut row = 0;
    summary.write(row, 0, "Range")?;
    summary.write_with_format(
        row,
        1,
        format!(
            "{} to {}",
            data.first_key_value().unwrap().0,
            data.last_key_value().unwrap().0
        ),
        &centered,
    )?;
    row += 1;

    summary.write(row, 0, "Primary")?;
    summary.write_with_format(row, 1, data.num_primary_files() as u32, &centered)?;
    summary.write(row, 2, "Missing")?;
    summary.write_with_format(
        row,
        3,
        (data.len() - data.num_primary_files()) as u32,
        &centered,
    )?;

    row += 1;
    summary.write(row, 0, "Reli")?;
    summary.write_with_format(row, 1, data.num_reli_files() as u32, &centered)?;
    summary.write(row, 2, "Missing")?;
    summary.write_with_format(
        row,
        3,
        (data.len() - data.num_reli_files()) as u32,
        &centered,
    )?;
    row += 1;

    summary.write(row, 0, "Matching Primary/Reli")?;
    summary.write_with_format(row, 1, data.num_primary_reli_pairs() as u32, &centered)?;
    row += 1;

    summary.write(row, 0, "Percentage Reli")?;
    summary.write_with_format(
        row,
        1,
        Formula::new(format!(
            "={}/{}",
            row_col_to_cell_absolute(3, 1),
            row_col_to_cell_absolute(1, 1)
        )),
        &percent_format,
    )?;

    summary.set_column_width_pixels(6, 230)?;
    summary.set_column_width_pixels(7, 230)?;
    summary.write_with_format(0, 6, "Primary Files", &centered_bold)?;
    summary.write_with_format(0, 7, "Reliability Files", &centered_bold)?;
    let mut row = 1;
    for (_, (p, r, _)) in data.iter() {
        let p_name = p
            .as_ref()
            .map(|(_, path)| quick_file_name(&path).into_owned())
            .unwrap_or("missing".into());
        let r_name = r
            .as_ref()
            .map(|(_, path)| quick_file_name(&path).into_owned())
            .unwrap_or("---".into());

        summary.write(row, 6, p_name)?;
        summary.write(row, 7, r_name)?;
        row += 1;
    }

    workbook.save(&format!("{}.xlsx", file_stem))?;
    Ok(())
}
