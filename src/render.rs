use std::collections::HashMap;
use std::io::{self,Write};
use crate::config::*;
use crate::player::*;
use crate::exit::Position;
use crate::{exit,wall};
pub(crate) const VIEW: [(Position, isize, isize); 21] = [
    (Position::N, 4, -2), (Position::N, 4, 2),
    (Position::N, 4, -1), (Position::N, 4, 1),
    (Position::N, 4, 0),
    (Position::O, 5, -1), (Position::O, 5, 1),
    (Position::O, 5, 0),
    (Position::A, 3, -2), (Position::B, 3, 2),
    (Position::C, 3, -1), (Position::D, 3, 1),
    (Position::E, 3, 0), (Position::F, 2, -1),
    (Position::G, 2, 1), (Position::H, 2, 0),
    (Position::I, 1, -1), (Position::J, 1, 1),
    (Position::K, 1, 0), (Position::L, 0, -1),
    (Position::M, 0, 1),
];

#[derive(Clone, Copy)]
struct Pixel { ch: char, color: Option<&'static str> }
impl Pixel { fn empty() -> Self { Self { ch: ' ', color: None } } }

struct Frame { pixels: [[Pixel; FRAME_WIDTH]; FRAME_HEIGHT] }

impl Frame {
    fn new() -> Self {
        let mut pixels = [[Pixel::empty(); FRAME_WIDTH]; FRAME_HEIGHT];
        for x in 1..FRAME_WIDTH - 1 {
            pixels[0][x] = Pixel { ch: '═', color: None };
            pixels[FRAME_HEIGHT - 1][x] = Pixel { ch: '═', color: None };
        }
        for y in 1..FRAME_HEIGHT - 1 {
            pixels[y][0] = Pixel { ch: '║', color: None };
            pixels[y][FRAME_WIDTH - 1] = Pixel { ch: '║', color: None };
        }
        pixels[0][0] = Pixel { ch: '╔', color: None };
        pixels[0][FRAME_WIDTH - 1] = Pixel { ch: '╗', color: None };
        pixels[FRAME_HEIGHT - 1][0] = Pixel { ch: '╚', color: None };
        pixels[FRAME_HEIGHT - 1][FRAME_WIDTH - 1] = Pixel { ch: '╝', color: None };
        Self { pixels }
    }
    fn overlay(&mut self, template: &str) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT { break; }
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH { break; }
                if symbol != '`' { self.pixels[y][x] = Pixel { ch: symbol, color: None }; }
            }
        }
    }
    fn overlay_colored(&mut self, template: &str, color: &'static str) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT { break; }
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH { break; }
                if symbol != '`' { self.pixels[y][x] = Pixel { ch: symbol, color: Some(color) }; }
            }
        }
    }
    fn draw_floor_text(&mut self, y: usize, text: &str) {
        if y >= FRAME_HEIGHT { return; }
        let chars: Vec<char> = text.chars().collect();
        let start = FRAME_WIDTH.saturating_sub(chars.len()) / 2;
        for (i, ch) in chars.into_iter().enumerate() {
            let x = start + i;
            if x > 0 && x < FRAME_WIDTH - 1 {
                self.pixels[y][x] = Pixel { ch, color: None };
            }
        }
    }
    fn draw_object(&mut self, lines: &[&str]) {
        let start = 9usize;
        for (i, line) in lines.iter().enumerate() {
            self.draw_floor_text(start + i, line);
        }
    }
    fn to_strings(&self) -> Vec<String> {
        self.pixels.iter().map(|row| {
            let mut line = String::new();
            for px in row {
                if let Some(color) = px.color {
                    line.push_str(color);
                    line.push(px.ch);
                    line.push_str(RESET);
                } else { line.push(px.ch); }
            }
            line
        }).collect()
    }
}


fn render_view_to_frame(player:&Player,doors:&HashMap<(isize,isize),bool>,key_found:bool,exit_open:bool)->Frame{
 let mut frame=Frame::new();
 for (pos,forward,side) in VIEW {let (x,y)=player.cell_at(forward,side);match get_block(x,y){
  Block::Wall=>frame.overlay(wall::get_wall_template(pos)),
  Block::Door=>if !*doors.get(&(x,y)).unwrap_or(&false){frame.overlay(exit::get_door_template(pos));},
  Block::Exit=>{let t=exit::get_door_template(pos);if exit_open{frame.overlay_colored(t,BRIGHT_GREEN);}else{frame.overlay_colored(t,RED);}},
  Block::Key if !key_found && side==0 && forward==1=>frame.draw_object(&["🗝"]),
  _=>{}
 }} frame
}
fn visible_from(player:&Player,target:(isize,isize))->bool{
 let dx=target.0-player.x as isize;let dy=target.1-player.y as isize;
 if dx.abs()>3||dy.abs()>3{return false;} if dx==0&&dy==0{return true;}
 // Bresenham ray: a wall itself is visible, cells behind it are hidden.
 let (x0,y0)=(player.x as isize,player.y as isize);let (x1,y1)=target;let adx=(x1-x0).abs();let ady=(y1-y0).abs();let sx=if x0<x1{1}else{-1};let sy=if y0<y1{1}else{-1};let mut err=adx-ady;let(mut x,mut y)=(x0,y0);
 loop {if x==x1&&y==y1{return true;}let e2=2*err;if e2>-ady{err-=ady;x+=sx;}if e2<adx{err+=adx;y+=sy;}if (x,y)!=(x1,y1)&&get_block(x,y)==Block::Wall{return false;}}
}
fn reveal(player:&Player,seen:&mut [[bool;MAP_WIDTH];MAP_HEIGHT]){for y in 0..MAP_HEIGHT{for x in 0..MAP_WIDTH{if visible_from(player,(x as isize,y as isize)){seen[y][x]=true;}}}}
fn minimap(
    player: &Player,
    doors: &HashMap<(isize, isize), bool>,
    seen: &[[bool; MAP_WIDTH]; MAP_HEIGHT],
    _key_found: bool,
    _exit_open: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    let border = "─".repeat(MAP_WIDTH);
    out.push(format!("{}┌{}┐{}", WHITE, border, RESET));

    for y in (0..MAP_HEIGHT).rev() {
        let mut row = String::new();
        for x in 0..MAP_WIDTH {
            let pos = (x as isize, y as isize);
            let ch = if pos == (player.x as isize, player.y as isize) {
                '@'
            } else if !seen[y][x] {
                ' '
            } else {
                match get_block(pos.0, pos.1) {
                    Block::Wall => '#',
                    Block::Floor => '.',
                    Block::Door => {
                        if *doors.get(&pos).unwrap_or(&false) { '/' } else { '+' }
                    }
                    Block::Key => '.',
                    Block::Exit => 'E',
                }
            };
            row.push(ch);
        }
        out.push(format!("{}│{}│{}", WHITE, row, RESET));
    }

    out.push(format!("{}└{}┘{}", WHITE, border, RESET));
    out
}

pub(crate) fn show(player:&Player,doors:&HashMap<(isize,isize),bool>,key_found:bool,exit_open:bool,seen:&mut [[bool;MAP_WIDTH];MAP_HEIGHT]){
 reveal(player,seen);print!("\x1b[2J\x1b[1;1H");let game=render_view_to_frame(player,doors,key_found,exit_open).to_strings();let map=minimap(player,doors,seen,key_found,exit_open);let controls=vec![
 "УПРАВЛЕНИЕ".to_string(),
 "W / S — ВПЕРЁД / НАЗАД".to_string(),
 "A / D — ПОВОРОТ".to_string(),
 "E — ВЗАИМОДЕЙСТВИЕ".to_string(),
 "Q — ВЫЙТИ ИЗ ИГРЫ".to_string(),
 String::new(),
 format!("ПОЗИЦИЯ ИГРОКА ({},{})", player.x, player.y),
 format!("НАПРАВЛЕНИЕ: {}", player.direction_name()),
 String::new(),
 "Задача".to_string(),
 "Найдите способ выбраться".to_string(),
 "из подземелья, попутно".to_string(),
 "открывая карту.".to_string(),
 String::new(),
 if exit_open {"ВЫХОД ОТКРЫТ".to_string()} else {"".to_string()}
];
 let h=game.len().max(map.len()).max(controls.len());for i in 0..h{let g=game.get(i).cloned().unwrap_or_else(||" ".repeat(FRAME_WIDTH));let m=map.get(i).cloned().unwrap_or_else(||format!("{}│{}│{}",WHITE," ".repeat(MAP_WIDTH),RESET));let c=controls.get(i).map(String::as_str).unwrap_or("");println!("{}   {}   {}",g,m,c);}let _=io::stdout().flush();
}
