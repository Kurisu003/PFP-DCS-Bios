#![allow(non_snake_case)]
#![allow(unused_imports)]

use std::{env, io, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};

use csv::{ReaderBuilder, StringRecord};

use crate::{inputHelper::{get_button_pressed_char, is_button_pressed}, types::{RwrInfo, TextBlock}};

static SEARCH_STRING: OnceLock<Mutex<String>> = OnceLock::new();

fn get_search_string() -> &'static Mutex<String> {
    SEARCH_STRING.get_or_init(|| Mutex::new(String::new()))
}

fn find_first_rwr_code<P: AsRef<Path>>(
    path: P,
    needle: &str,
    has_headers: bool,
) -> csv::Result<Option<StringRecord>> {

    let exe = env::current_exe()?;
    let dir = exe.parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "Executable has no parent"))?;

    let csv_path = dir.join(path);

    let mut rdr = ReaderBuilder::new()
        .has_headers(has_headers)
        .delimiter(b';')
        .trim(csv::Trim::All)
        .from_path(csv_path)?;


    for rec in rdr.records() {
        let rec = rec?;                    // parse the next row
        if let Some(field) = rec.get(2) {  // third column is index 2
            if field == needle {
                return Ok(Some(rec));
            }
        }
    }
    Ok(None)
}

fn csv_line_to_rwr_info(csv_line: Result<Option<StringRecord>, csv::Error>)-> RwrInfo{
    let mut result = RwrInfo {
        abrv: String::new(),
        nato_name: String::new(),
        rwr_code: String::new(),
        rng_nm: String::new(),
        rng_km: String::new(),
        alt_ft: String::new(),
        alt_mtr: String::new(),
        flr: String::new(),
        chf: String::new(),
        ecm: String::new(),
        lock_time: String::new(),
        guidance: String::new(),
    };

    match csv_line {
        Ok(Some(rec)) => {
            // Access by column index (0-based)
            result.abrv = rec.get(0).unwrap_or("").to_string();
            result.nato_name = rec.get(1).unwrap_or("").to_string();
            result.rwr_code = rec.get(2).unwrap_or("").to_string();
            result.rng_nm = rec.get(5).unwrap_or("").to_string();
            result.rng_km = rec.get(6).unwrap_or("").to_string();
            result.alt_ft = rec.get(7).unwrap_or("").to_string();
            result.alt_mtr = rec.get(8).unwrap_or("").to_string();
            result.flr = rec.get(9).unwrap_or("").to_string();
            result.chf = rec.get(10).unwrap_or("").to_string();
            result.ecm = rec.get(11).unwrap_or("").to_string();
            result.lock_time = rec.get(11).unwrap_or("").to_string();
            result.guidance = rec.get(12).unwrap_or("").to_string();
        }
        Ok(None) => println!("No match found."),
        Err(e)    => eprintln!("Error: {e}"),
    }
    return result;
}

pub fn get_search_mode_disp()-> Vec<TextBlock>{
    // Constructing searchstring
    let mut search_string = get_search_string().lock().unwrap();

    let mut res: Vec<TextBlock> = Vec::new();

    if(is_button_pressed("CLR")){
        search_string.clear();
    }
    if(is_button_pressed("DEL")){
        search_string.pop();
    }
    let pressed_button = get_button_pressed_char();
    if(pressed_button != ""){
        search_string.push_str(&pressed_button);
    }



    // getting csv lines
    let csv_line = find_first_rwr_code("RWR.csv", &search_string, true);
    let rwr_info = csv_line_to_rwr_info(csv_line);

    // Just formatting shenanigans
    let abrv_string = String::from("Abrv: ") + &rwr_info.abrv + &" ".repeat(24-6-rwr_info.abrv.len()).as_str();
    let nato_string = String::from("Nato: ") + &rwr_info.nato_name + &" ".repeat(24-6-rwr_info.nato_name.len()).as_str();
    let rwr_string = String::from("Rwr: ") + &rwr_info.rwr_code + &" ".repeat(24-5-rwr_info.rwr_code.len()).as_str();
    let rng_nm_string = String::from("NM: ") + &rwr_info.rng_nm + &" ".repeat(24-4-rwr_info.rng_nm.len()).as_str();
    let alt_ft_string = String::from("Alt Feet: ") + &rwr_info.alt_ft + &" ".repeat(24-10-rwr_info.alt_ft.len()).as_str();
    let flr_string = String::from("Flare: ") + &rwr_info.flr + &" ".repeat(24-7-rwr_info.flr.len()).as_str();
    let chf_string = String::from("Chaff: ") + &rwr_info.chf + &" ".repeat(24-7-rwr_info.chf.len()).as_str();
    let ecm_string = String::from("ECM: ") + &rwr_info.ecm + &" ".repeat(24-5-rwr_info.ecm.len()).as_str();
    let lock_time_string = String::from("Lock time: ") + &rwr_info.lock_time + &" ".repeat(24-11-rwr_info.lock_time.len()).as_str();
    let guidance_string = String::from("Guidance: ") + &rwr_info.guidance + &" ".repeat(24-10-rwr_info.guidance.len()).as_str();

    let final_string = abrv_string + &nato_string + &rwr_string + &rng_nm_string + &alt_ft_string + &flr_string + &chf_string + &ecm_string + &lock_time_string +&guidance_string;

    res.push(
        TextBlock {
            text: String::from("Search String: ") + search_string.as_str() + " ".repeat(9-search_string.len()).as_str(),
            bg: (String::from("black")),
            fg: (String::from("green"))
        }
    );

    res.push(
        TextBlock {
            text: final_string,
            bg: (String::from("black")),
            fg: (String::from("green"))
        }
    );


    return res;
}