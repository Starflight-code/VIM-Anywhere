use std::io::Read;
use std::process;
use std::{env, fs, io::Write, process::Stdio};
use wl_clipboard_rs::paste::{ClipboardType, Error, MimeType, Seat, get_contents};

fn read_clipboard() -> String {
    let result = get_contents(ClipboardType::Regular, Seat::Unspecified, MimeType::Text);
    match result {
        Ok((mut pipe, _)) => {
            let mut contents = vec![];
            pipe.read_to_end(&mut contents)
                .expect("failed to read from clipboard");
            let content = String::from_utf8_lossy(&contents).to_string();
            return content;
        }

        Err(Error::NoSeats) | Err(Error::ClipboardEmpty) | Err(Error::NoMimeType) => {
            panic!("clipboard is empty or doesn't contain text");
        }

        Err(err) => {
            panic!("error fetching clipboard content: {:?}", err)
        }
    }
}

fn main() {
    let editor_command = env::var("EDITOR").unwrap_or(String::from("vim"));
    let mut editfile = env::temp_dir();
    editfile.push("vim_anywhere.editor_file.txt");

    let mut handler = fs::File::create(&editfile).expect("failed to create editfile");
    handler
        .write_all(read_clipboard().as_bytes())
        .expect("failed to write to editfile");
    handler
        .sync_all()
        .expect("failed to flush editorfile IO buffer");

    println!("Waiting for editor to exit...");

    let mut editor = process::Command::new(editor_command)
        .args(&[editfile.to_str().expect("failed to convert path to string")])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .spawn()
        .expect("failed to launch editor");

    editor.wait().expect("failed to wait for editor to exit");

    let mut buffer = String::new();
    let mut reader = fs::File::open(&editfile).expect("could not open editfile");
    let _ = reader
        .read_to_string(&mut buffer)
        .expect("could not read editfile");
    buffer.pop();

    fs::remove_file(&editfile).expect("failed to delete editfile");

    process::Command::new("wl-copy")
        .args(&[buffer.clone()])
        .spawn()
        .expect("failed to launch wl-copy")
        .wait()
        .expect("wl-copy failed to return");
}
