use std::path::PathBuf;

fn main() {
    let variable = std::fs::read_dir("/home/xpPhantom/Downloads/").unwrap();
    for i in variable{
        let pathing = i.unwrap().path();
        if pathing.is_dir(){
            continue;
        }
        let extensh = pathing.extension().unwrap().to_str().unwrap();
        let mut newpath = match extensh {
            "pdf" | "docx" | "xlsx" | "pptx" | "odp" => {
                PathBuf::from("/home/xpPhantom/Documents/!Unsorted/")
            }
            "png" | "jpg" | "jpeg" | "gif" | "xcf" | "svg" => {
                PathBuf::from("/home/xpPhantom/Pictures/!Unsorted/")
            }
            "mp3" | "flac" | "wav" => {
                PathBuf::from("/home/xpPhantom/Music/!Unsorted/")
            }
            "mp4" | "mkv" | "webm" => {
                PathBuf::from("/home/xpPhantom/Videos/!Unsorted/")
            }
            "AppImage" | "x86_64" => {
                PathBuf::from("/home/xpPhantom/Videos/!Unsorted/")
            }
            _ => {
                continue;
            }
        };

        newpath.push(pathing.file_name().unwrap());
        if newpath.exists(){
            continue;
        }
        std::fs::rename(pathing, newpath).unwrap();
    }
}