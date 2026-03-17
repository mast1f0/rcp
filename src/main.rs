use std::fs;
use nix::unistd::{write, read};
use clap::{Parser};
use std::os::fd::{AsFd};
use fs::File;

#[derive(Parser)]
#[command(author, version, about)]
struct Args{
    path: std::path::PathBuf,
    path2: std::path::PathBuf,
}

fn main(){
    let args = Args::parse();
    if !args.path.exists(){
        println!("{} didnt exists", args.path.to_str().unwrap());
    }
    let file = File::open(&args.path).unwrap();
    let fd = file.as_fd();

    if args.path2.exists(){
        println!("{} already exists", args.path2.to_str().unwrap());
        return;
    }
    let file2 = File::create(&args.path2).unwrap();
    let fd_2 = file2.as_fd();

    let mut buf : [u8; 1024] = [0; 1024];
    loop {
        let last_byte = read(fd, &mut buf).expect("can't read from file");
        if last_byte == 0 { break; }
        write(fd_2, &buf[..last_byte]).expect("can't write to file");
    }
}