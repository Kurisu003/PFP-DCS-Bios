#![allow(non_snake_case)]
use anyhow::{ Context, Result };
use hidapi::{ HidDevice };
use std::thread;
use std::time::Duration;
use maplit::hashmap;

use crate::types::TextBlock;

const PAD_TO_LEN: Option<usize> = None; // e.g. Some(64) if fixed-size reports are required
const PREPEND_REPORT_ID_00: bool = false; // set true if reports must start with 0x00


fn fix_text_length(mut block: Vec<TextBlock>) -> Vec<TextBlock>{
    let max_len = 24*14;
    let total_len: usize = block.iter().map(|element| element.text.len()).sum();

    // Cuts off at the end
    if total_len > max_len{
        let mut remaining: usize = max_len;
        for(_, element) in block.iter_mut().enumerate(){
            let s: &str = &element.text;

            if remaining <= 0 {
                element.text = String::from("");
                continue;
            }

            if s.len() > remaining{
                element.text = s.chars().take(remaining).collect();
                remaining = 0;
            }
            else{
                remaining -= s.len();
            }
        }
    }
    // Pads the end if too short
    else if total_len < max_len{
        let spaces_needed = max_len - total_len;
        if let Some(last) = block.last_mut(){
            last.text.push_str(&" ".repeat(spaces_needed));
        }
    }
    return block;
}

fn get_payload_from_blocks(blocks: &Vec<TextBlock>) -> Vec<u8>{
    let fg_lookup = hashmap! {
        String::from("orange") => 0,
        String::from("white") => 1,
        String::from("cyan") => 2,
        String::from("green") => 3,
        String::from("magenta") => 4,
        String::from("red") => 5,
        String::from("yellow") => 6
    };

    let bg_lookup = hashmap!{
        String::from("black") => 0,
        String::from("green") => 1,
        String::from("gray") => 2,
        String::from("orange") => 3,
        String::from("purple") => 4
    };

    // pass cloned version of referenced block to fix_text_length
    // and then continue working with that
    let fixed_block: Vec<TextBlock> = fix_text_length(blocks.clone());

    let mut payload: Vec<u8> = Vec::new();
    for element in fixed_block{
        let mut fg: &String = &element.fg.clone();
        let mut bg: &String = &element.bg.clone();

        let white: String = String::from("white");
        let black: String = String::from("black");

        fg = if fg_lookup.contains_key(fg) { fg } else { &white };
        bg = if bg_lookup.contains_key(bg) { bg } else { &black };

        let prefix_byte: u8 = 0x21 + 0x21 * fg_lookup[fg] + 0xC * bg_lookup[bg];

        let text_bytes: Vec<u8> = element.text
            .chars()
            .map(|c| if c.is_ascii() { c as u8 } else { b'?' })
            .collect();

        let mut block_playload: Vec<u8> = Vec::new();
        for byte in text_bytes.iter(){
            block_playload.extend([prefix_byte, 0x00, *byte])
        }

        payload.extend(block_playload)
    }

    return payload
}

fn text_to_hex_packet(blocks: &Vec<TextBlock>) -> Vec<Vec<u8>>{
    let mut packets: Vec<Vec<u8>> = Vec::new();
    let payload: Vec<u8> = get_payload_from_blocks(blocks);

    let mut i = 0;
    while i < payload.len(){
        let mut chunk: Vec<u8> = payload[i..(i + 63).min(payload.len())].to_vec();
        i += 63;
        let remaining: usize = 63usize.saturating_sub(chunk.len());
        let triplets_remaining: usize = remaining / 3;

        for _ in 0..triplets_remaining{
            chunk.extend_from_slice(&[0x42, 0x00, 0x20]);
        }
        chunk.resize(63,0x00);

        let mut packet: Vec<u8> = Vec::with_capacity(1 + chunk.len());
        packet.push(0xF2);
        packet.extend_from_slice(&chunk);

        packets.push(packet);
    }
    return packets;
}

pub fn send_text_to_disp(device: &HidDevice,write_delay: f32, blocks: &Vec<TextBlock>) {
    let hex_packets = text_to_hex_packet(blocks);
    for (_, element )in hex_packets.iter().enumerate(){
        #[warn(unused_must_use)]
        let _ = device.write(&element);
        thread::sleep(Duration::from_secs_f32(write_delay));

    }
}

pub fn send_init_from_file(device: &HidDevice, init_path: &str, delay_secs: f32) -> Result<usize> {
    use std::fs::File;
    use std::io::{ BufRead, BufReader };
    use regex::Regex;

    let list_re = Regex::new(r"\[\s*(.*?)\s*\]")?;
    let byte_re = Regex::new(r"(0x[0-9A-Fa-f]+|\d+)")?;

    let file = File::open(init_path).with_context(|| format!("Failed to open {}", init_path))?;
    let reader = BufReader::new(file);

    let mut sent = 0usize;
    for raw in reader.lines() {
        let line = raw?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let pkt_opt = parse_write_line(line, &list_re, &byte_re)?;
        if let Some(mut pkt) = pkt_opt {
            if PREPEND_REPORT_ID_00 && pkt.first().copied().unwrap_or(0xff) != 0x00 {
                pkt.insert(0, 0x00);
            }
            if let Some(n) = PAD_TO_LEN {
                if pkt.len() < n {
                    pkt.resize(n, 0x00);
                }
            }

            let n = device.write(&pkt)?;
            // println!("Wrote {:>3} bytes: {:02X?}", n, &pkt);
            sent += 1;
            thread::sleep(Duration::from_secs_f32(delay_secs));
        }
    }
    Ok(sent)
}

fn parse_write_line(
    line: &str,
    list_re: &regex::Regex,
    byte_re: &regex::Regex
) -> Result<Option<Vec<u8>>> {
    let m = if let Some(m) = list_re.captures(line) {
        m
    } else {
        return Ok(None);
    };
    let body = m.get(1).unwrap().as_str();

    let mut out: Vec<u8> = Vec::new();
    for cap in byte_re.captures_iter(body) {
        let token = cap.get(1).unwrap().as_str();
        let v = if token.starts_with("0x") || token.starts_with("0X") {
            u16::from_str_radix(&token[2..], 16)?
        } else {
            token.parse::<u16>()?
        };
        anyhow::ensure!(v <= 255, "Byte out of range 0..255: {}", v);
        out.push(v as u8);
    }
    Ok(Some(out))
}