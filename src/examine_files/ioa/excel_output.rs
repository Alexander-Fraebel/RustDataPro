use crate::{
    data::{IoaData, Ksf},
    examine_files::ioa::{ioa_page::IoaDataMap, quick_file_name},
};
use anyhow::Result;
use egui::Key;
use rust_xlsxwriter::*;

fn write_excel_line<'a>(
    worksheet: &'a mut Worksheet,
    row: u32,
    name: &'static str,
    it: impl Iterator<Item = (&'a Key, &'a f32)>,
) -> Result<()> {
    let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();
    let num_format = Format::new()
        .set_align(FormatAlign::Center)
        .set_num_format("0%");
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
    let key_data = workbook.add_worksheet();
    key_data.set_name("Key Data")?;
    key_data.set_column_width_pixels(0, 150)?;
    key_data.set_column_range_width_pixels(1, 36, 85)?;

    let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();

    let map = merged_ksf.create_map();
    let mut col = 1;
    let mut row = 1;
    for (k, _) in ioa_data.interval.iter() {
        key_data.write_with_format(
            0,
            col,
            map.get(k).unwrap_or(&String::from("UNKNOWN KEY")),
            &centered_bold,
        )?;
        col += 1;
    }
    write_excel_line(
        key_data,
        row,
        "Exact Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.exact)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Partial Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.partial)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.total)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Occurence Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.occurence)),
    )?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Nonoccurence Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.nonoccurence)),
    )?;
    row += 1;
    write_excel_line(key_data, row, "Total Count", ioa_data.total_count.iter())?;
    row += 1;
    write_excel_line(
        key_data,
        row,
        "Total Duration",
        ioa_data.total_duration.iter(),
    )?;

    let data_sources = workbook.add_worksheet();
    data_sources.set_name("Sources")?;
    data_sources.set_column_width_pixels(1, 230)?;
    data_sources.set_column_width_pixels(2, 230)?;
    data_sources.write_with_format(0, 1, "Primary Files", &centered_bold)?;
    data_sources.write_with_format(0, 2, "Reliability Files", &centered_bold)?;
    let mut row = 1;
    for (_, (p, r)) in data.iter() {
        let p_name = p
            .as_ref()
            .map(|(_, path)| quick_file_name(&path).into_owned())
            .unwrap_or("Missing".into());
        let r_name = r
            .as_ref()
            .map(|(_, path)| quick_file_name(&path).into_owned())
            .unwrap_or("Missing".into());

        data_sources.write(row, 1, p_name)?;
        data_sources.write(row, 2, r_name)?;
        row += 1;
    }

    let summary = workbook.add_worksheet();
    summary.set_name("Summary")?;

    summary.set_column_width_pixels(0, 250)?;

    let mut row = 0;
    summary.write(row, 0, "Range of Sessions")?;
    summary.write(
        row,
        1,
        format!(
            "{} - {}",
            data.first_key_value().unwrap().0,
            data.last_key_value().unwrap().0
        ),
    )?;
    row += 1;
    summary.write(row, 0, "Primary Data Files")?;
    summary.write(row, 1, data.num_primary_files() as u32)?;
    row += 1;
    summary.write(row, 0, "Reli Data Files")?;
    summary.write(row, 1, data.num_reli_files() as u32)?;
    row += 1;
    summary.write(row, 0, "Sessions with Primary and Reli Data")?;
    summary.write(row, 1, data.num_primary_reli_pairs() as u32)?;
    row += 1;
    summary.write(row, 0, "Percentage Reli")?;
    summary.write(row, 1, Formula::new("=B4/B2"))?;
    // row += 1;

    workbook.save(&format!("{}.xlsx", file_stem))?;
    Ok(())
}
