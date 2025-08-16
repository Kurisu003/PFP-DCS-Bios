#![allow(non_snake_case)]
use std::collections::HashMap;
use crate::types::TextBlock;


fn get_value_by_address(values: &HashMap<u16, [u8; 2]>, address: u16) -> [u8; 2] {
    values.get(&address).copied().unwrap_or([0, 0])
}

fn addrs_to_65k_num_as_string(values: &HashMap<u16, [u8; 2]>, adrs: Vec<u16>) -> String{
    let mut text = String::from("");


    for add in adrs{
        let raw = get_value_by_address(values, add);
        let formatted = (f32::from(u16::from_le_bytes(raw)) / 6553.5).round();
        text += &formatted.to_string();
    }

    return text;
}

fn map_byte_to_char(b: u8) -> char {
    match b {
        0xB0 => '.',                 // custom mapping
        0xA1 => ']',                 // custom mapping
        0xAB => '<',                 // custom mapping
        0xBB => '>',                 // custom mapping
        0xA9 => '@',                 // custom mapping
        0xAE => '^',                 // custom mapping
        0xB6 => '_',                 // custom mapping
        0xB1 => '~',                 // custom mapping
        0x20..=0x7E => b as char,    // printable ASCII
        _ => '?',                    // fallback for non-ASCII bytes
    }
}

pub fn get_string_by_addr_and_len(
    values: &HashMap<u16, [u8; 2]>,
    base_addr: u16,
    length: u16,                    // length in BYTES; each cell is 2 bytes
) -> String {
    let cells = (length / 2) as usize;
    let mut out = String::with_capacity(length as usize);

    for i in 0..cells {
        let addr = base_addr.wrapping_add((2 * i) as u16);
        let [b0, b1] = get_value_by_address(values, addr);
        out.push(map_byte_to_char(b0));
        out.push(map_byte_to_char(b1));
    }

    out
}

pub fn get_AV8B_text(values: &HashMap<u16, [u8; 2]>) -> Vec<TextBlock>{
    let mut testVec: Vec<TextBlock> = Vec::new();


    let h2O_addrs = vec![0x78aa, 0x78ac];
    let mut h2O_text = "H2O : ".to_string();
    h2O_text += &addrs_to_65k_num_as_string(values, h2O_addrs);
    h2O_text += &"0".to_string();


    let rpm_addrs = vec![0x7890, 0x7892, 0x7894, 0x7896];
    let mut rpm_text = "RPM: ".to_string();
    rpm_text += &addrs_to_65k_num_as_string(values, rpm_addrs);

    let fuel_addrs = vec![0x78b2, 0x78b4, 0x78b6, 0x78b8, 0x78ba];
    let mut fuel_text = "Fuel: ".to_string();
    fuel_text += &addrs_to_65k_num_as_string(values, fuel_addrs);

    let nozzle_addrs = vec![0x78ae];
    let mut nozzle_text = "Noz: ".to_string();
    nozzle_text += &format!("{}", (addrs_to_65k_num_as_string(values, nozzle_addrs).parse::<f32>().unwrap_or(0.0) * 12.5) as i32);


    let combined_string = h2O_text + &" ".repeat(6) + &rpm_text + &fuel_text + &" ".repeat(4) + &nozzle_text;
    let combined_len = combined_string.len();

    testVec.push(
        TextBlock {
            text: combined_string +
                &" ".repeat(136-combined_len),
            bg: (String::from("black")),
            fg: (String::from("green"))
        }
    );

    return testVec;
}

pub fn get_A10C2_text(values: &HashMap<u16, [u8; 2]>) -> Vec<TextBlock>{
    let mut cdu_text = String::new();
    let cdu_addrs: [u16; 10] = [0x11c0, 0x11d8, 0x11f0, 0x1208, 0x1220, 0x1238, 0x1250, 0x1268, 0x1280, 0x1298];

    cdu_text.push_str(&" ".repeat(24*4));
    for addr in cdu_addrs{
        let text_raw = get_string_by_addr_and_len(values, addr, 24);
        cdu_text.push_str(&text_raw);
    }

    let mut testVec: Vec<TextBlock> = Vec::new();
    testVec.push(
        TextBlock {
            text: cdu_text,
            bg: (String::from("black")),
            fg: (String::from("green"))
        }
    );
    return testVec;
}

pub fn get_AH64D_text(values: &HashMap<u16, [u8;2]>)-> Vec<TextBlock>{

    // checks
    let is_cpg = (u16::from_le_bytes(get_value_by_address(values, 0x8750))&0x0100) == 256;
    let own_kdu_adr: u16 = if is_cpg {0x80ac} else {0x808e};
    let other_kdu_adr: u16 = if !is_cpg {0x80ac} else {0x808e};
    let mut adv_string = String::new();
    let mut warn_str = String::new();
    let mut caut_str = String::new();
    let mut own_kdu_str = String::new();
    let mut lines: Vec<String> = Vec::new();
    let line_base_id = 0x80c2;
    let mut blocks_vec: Vec<TextBlock> = Vec::new();

    for i in 0..=6{
        let id = line_base_id + i*56;
        lines.push(get_string_by_addr_and_len(values, id, 56));
    }

    // Advisories
    for i in 0..6{
        let adv = lines[i][38..].to_string();
        adv_string += &adv;
        adv_string += &" ".repeat(24-adv.len());
    }
    blocks_vec.push(
        TextBlock {
            text: adv_string,
            bg: (String::from("black")),
            fg: (String::from("yellow"))
        }
    );

    // Warnings
    for i in 0..3{
        let warn = lines[i][19..37].to_string();
        warn_str += &warn;
        warn_str += &" ".repeat(24-warn.len());
    }
    blocks_vec.push(
        TextBlock {
            text: warn_str,
            bg: (String::from("black")),
            fg: (String::from("red"))
        }
    );

    // Cautions
    for i in 0..3{
        let caut = lines[i][0..18].to_string();
        caut_str += &caut;
        caut_str += &" ".repeat(24-caut.len());
    }
    blocks_vec.push(
        TextBlock {
            text: caut_str,
            bg: (String::from("black")),
            fg: (String::from("orange"))
        }
    );

    // Keyboard Display Unit
    own_kdu_str += &get_string_by_addr_and_len(values, own_kdu_adr, 22);
    own_kdu_str += "  ";
    blocks_vec.push(
        TextBlock {
            text: own_kdu_str,
            bg: (String::from("black")),
            fg: (String::from("green"))
        }
    );

    let other_kdu_string = get_string_by_addr_and_len(values, other_kdu_adr, 22);
    blocks_vec.push(
        TextBlock {
            text: other_kdu_string,
            bg: (String::from("black")),
            fg: (String::from("white"))
        }
    );
    return blocks_vec;
}

pub fn get_module_name(values: &HashMap<u16, [u8; 2]>) -> String{
    return get_string_by_addr_and_len(values, 0x0000, 24);
}