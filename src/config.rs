use std::collections::HashMap;
use std::sync::OnceLock;
pub(crate) const MAP_WIDTH: usize = 20;
pub(crate) const MAP_HEIGHT: usize = 13;
pub(crate) const FRAME_WIDTH: usize = 26;
pub(crate) const FRAME_HEIGHT: usize = 14;
pub(crate) const WHITE: &str = "\x1b[97m";
pub(crate) const RED: &str = "\x1b[31m";
pub(crate) const BRIGHT_GREEN: &str = "\x1b[92m";
pub(crate) const RESET: &str = "\x1b[0m";
pub(crate) const PLAYER_START: (isize,isize) = (1,1);
pub(crate) const KEY_POS: (isize,isize) = (5,11);
pub(crate) const EXIT_POS: (isize,isize) = (18,11);
pub(crate) const DOOR_POSITIONS: [(isize,isize);6] = [(5,1),(9,3),(15,5),(3,9),(11,11),(17,7)];
#[derive(Debug,Clone,Copy,PartialEq)]
pub(crate) enum Block { Wall, Floor, Door, Exit, Key }
static MAZE: OnceLock<[[Block;MAP_WIDTH];MAP_HEIGHT]> = OnceLock::new();
pub(crate) fn maze() -> &'static [[Block;MAP_WIDTH];MAP_HEIGHT] { MAZE.get_or_init(|| {
 let mut m=[[Block::Wall;MAP_WIDTH];MAP_HEIGHT];
 let mut stack=vec![(1isize,1isize)];
 let mut seed=0xD06E_2026u32;
 m[1][1]=Block::Floor;
 // Генерируем связный лабиринт под размер 20×13.
 while let Some(&(x,y))=stack.last(){
  let mut opts=Vec::new();
  for (dx,dy) in [(0,2),(2,0),(0,-2),(-2,0)] {
   let nx=x+dx; let ny=y+dy;
   if nx>0 && ny>0 && nx<19 && ny<12 && m[ny as usize][nx as usize]==Block::Wall {
    opts.push((nx,ny,dx,dy));
   }
  }
  if opts.is_empty(){stack.pop();}
  else {
   seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
   let (nx,ny,dx,dy)=opts[seed as usize%opts.len()];
   m[(y+dy/2) as usize][(x+dx/2) as usize]=Block::Floor;
   m[ny as usize][nx as usize]=Block::Floor;
   stack.push((nx,ny));
  }
 }
 // Несколько дополнительных проходов, тупики и небольшие комнаты.
 for y in 1..11 { for x in 1..19 {
  let h=x%2==0 && y%2==1 && m[y][x]==Block::Wall && m[y][x-1]==Block::Floor && m[y][x+1]==Block::Floor;
  let v=y%2==0 && x%2==1 && m[y][x]==Block::Wall && m[y-1][x]==Block::Floor && m[y+1][x]==Block::Floor;
  if h || v { seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); if seed%100<14 {m[y][x]=Block::Floor;} }
 }}
 for y in 3..=4 { for x in 3..=6 { m[y][x]=Block::Floor; } }
 for y in 7..=9 { for x in 12..=15 { m[y][x]=Block::Floor; } }
 // Гарантированный проход к ключу и выходу.
 for (x,y) in [(15,9),(16,9),(17,9),(17,10),(17,11),(18,11)] {m[y][x]=Block::Floor;}
 m[1][1]=Block::Floor;
 for &(x,y) in &DOOR_POSITIONS { if x>0&&y>0&&x<19&&y<12 {m[y as usize][x as usize]=Block::Door;} }
 m[KEY_POS.1 as usize][KEY_POS.0 as usize]=Block::Key;
 m[EXIT_POS.1 as usize][EXIT_POS.0 as usize]=Block::Exit;
 m
})}
pub(crate) fn get_block(x:isize,y:isize)->Block{if x<0||y<0||x>=MAP_WIDTH as isize||y>=MAP_HEIGHT as isize{Block::Wall}else{maze()[y as usize][x as usize]}}
pub(crate) fn player_can_enter(b:Block,p:(isize,isize),doors:&HashMap<(isize,isize),bool>,exit_open:bool)->bool{match b{Block::Wall=>false,Block::Door=>*doors.get(&p).unwrap_or(&false),Block::Exit=>exit_open,_=>true}}
