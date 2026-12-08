use crate::{
    data::{IoaData, IoaDataMap, Ksf},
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
) -> Result<()> {
    let mut workbook = Workbook::new();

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
        .set_num_format("0.00%");

    let map = merged_ksf.create_map();

    let mut col = 1;
    let mut row = 1;
    for (k, _) in ioa_data.iter() {
        key_data.write_with_format(
            0,
            col,
            format!(
                "{}: {}",
                k.symbol_or_name(),
                map.get(k).unwrap_or(&String::from("UNKNOWN"))
            ),
            &centered_bold,
        )?;
        col += 1;
    }
    write_excel_line(
        key_data,
        row,
        "Exact Interval",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.exact)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Partial Interval",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.partial)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Interval",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.total)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Occurrence Interval",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.occurrence)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Nonoccurrence Interval",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.nonoccurrence)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Count",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.total_count)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Duration",
        ioa_data
            .iter()
            .map(|interval| (interval.0, &interval.1.total_duration)),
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
    for (k, _) in ioa_data.iter() {
        row = 0;
        session_breakdown.merge_range(
            row,
            col,
            row,
            col + 6,
            &format!(
                "{}: {}",
                k.symbol_or_name(),
                map.get(k).unwrap_or(&String::from("UNKNOWN")),
            ),
            &centered_bold,
        )?;
        row += 1;
        session_breakdown.write(row, col, "Exact Interval")?;
        col += 1;
        session_breakdown.write(row, col, "Partial Interval")?;
        col += 1;
        session_breakdown.write(row, col, "Total Interval")?;
        col += 1;
        session_breakdown.write(row, col, "Occurence")?;
        col += 1;
        session_breakdown.write(row, col, "Nonoccurrence")?;
        col += 1;
        session_breakdown.write(row, col, "Ratio of Count")?;
        col += 1;
        session_breakdown.write(row, col, "Ratio of Duration")?;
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
            col += 1;
        }
        row += 1;
    }

    /////////////
    // SUMMARY //
    /////////////
    let summary = workbook.add_worksheet();
    summary.set_name("Summary")?;
    summary.set_column_width_pixels(0, 150)?;

    let mut row = 0;
    summary.write(row, 0, "Range")?;
    summary.write(
        row,
        1,
        format!(
            "{} to {}",
            data.first_key_value().unwrap().0,
            data.last_key_value().unwrap().0
        ),
    )?;
    row += 1;

    summary.write(row, 0, "Primary")?;
    summary.write(row, 1, data.num_primary_files() as u32)?;
    summary.write(row, 2, "Num Missing")?;
    summary.write(row, 3, (data.len() - data.num_primary_files()) as u32)?;

    row += 1;
    summary.write(row, 0, "Reli")?;
    summary.write(row, 1, data.num_reli_files() as u32)?;
    summary.write(row, 2, "Num Missing")?;
    summary.write(row, 3, (data.len() - data.num_reli_files()) as u32)?;
    row += 1;

    summary.write(row, 0, "Matching Primary/Reli")?;
    summary.write(row, 1, data.num_primary_reli_pairs() as u32)?;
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
