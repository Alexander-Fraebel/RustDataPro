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
    format: &Format,
) -> Result<()> {
    let centered_bold = Format::new().set_align(FormatAlign::Center).set_bold();
    worksheet.write_with_format(row, 0, name, &centered_bold)?;
    let mut col = 1;
    for (_, n) in it {
        worksheet.write_number_with_format(row, col, *n, format)?;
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
    let data_summary = workbook.add_worksheet();
    data_summary.set_name("Summary")?;
    data_summary.set_column_width(0, 22)?;
    data_summary.set_column_range_width(1, 20, 10)?;

    let num_format = Format::new().set_num_format("0%");

    let map = merged_ksf.create_map();
    let mut col = 1;
    let mut row = 1;
    for (k, _) in ioa_data.interval.iter() {
        data_summary.write(0, col, map.get(k).unwrap_or(&String::from("UNKNOWN KEY")))?;
        col += 1;
    }
    write_excel_line(
        data_summary,
        row,
        "Exact Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.exact)),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Partial Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.partial)),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Total Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.total)),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Occurence Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.occurence)),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Nonoccurence Interval",
        ioa_data
            .interval
            .iter()
            .map(|interval| (interval.0, &interval.1.nonoccurence)),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Total Count",
        ioa_data.total_count.iter(),
        &num_format,
    )?;
    row += 1;
    write_excel_line(
        data_summary,
        row,
        "Total Duration",
        ioa_data.total_duration.iter(),
        &num_format,
    )?;

    let data_sources = workbook.add_worksheet();
    data_sources.set_name("Sources")?;
    data_sources.set_column_width_pixels(1, 230)?;
    data_sources.set_column_width_pixels(2, 230)?;
    data_sources.write(0, 1, "Primary Files")?;
    data_sources.write(0, 2, "Reliability Files")?;
    let mut ctr = 1;
    for (_, (p, r)) in data.iter() {
        if let Some(p) = p {
            if let Some(r) = r {
                data_sources.write(ctr, 1, quick_file_name(&p.1))?;
                data_sources.write(ctr, 2, quick_file_name(&r.1))?;
            }
        } else {
            data_sources.write(ctr, 1, "Missing")?;
        }
        ctr += 1;
    }

    workbook.save(&format!("{}.xlsx", file_stem))?;
    Ok(())
}
