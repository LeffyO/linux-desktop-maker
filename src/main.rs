use std::{env, fs, path::PathBuf};

use crossterm::event::{Event, read, KeyCode};
use ratatui::{DefaultTerminal, Frame, layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Style, Stylize}, text::{Line, Span}, widgets::{Block, BorderType, List, ListItem, ListState, Paragraph}};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    ratatui::run(apps)
}

fn read_folder(path: &PathBuf) -> Vec<String> {
    let mut list = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().to_string();
            list.push(name);
        }
    }
    list.sort();
    list
}

fn create_file(fpath: &String, inputname: &String, picpath: &String) -> Result<()> {
    let user = env::var("USER")?;
    let content = format!(
        "[Desktop Entry]\nName={}\nExec={}\nIcon={}\nType=Application\n",
        inputname,
        fpath,
        picpath
    );
    let desktop_file_path = format!("/home/{}/.local/share/applications/{}.desktop", user, inputname);
    fs::write(desktop_file_path, content)?;
    Ok(())
}

fn apps(terminal: &mut DefaultTerminal) -> Result<()> {

    let mut path = PathBuf::from("/");
    let mut files = read_folder(&path);
    let mut fpath = String::new();

    let mut picdir = PathBuf::from("/");
    let mut picfiles = read_folder(&picdir);
    let mut picpath = String::new();

    let mut selection = 0;
    let mut fopen: bool = false;
    let mut picopen: bool = false;
    let mut fselect = ListState::default();
    let mut picselect = ListState::default();

    let mut inputname = String::new();
    let mut namespan = String::new();
    let mut inopen: bool = false;

    

    loop {
        terminal.draw(|f| frames(f, selection, fopen, picopen, fselect.clone(), picselect.clone(), &files, &fpath, &picfiles, &picpath, inputname.clone(), namespan.clone(), inopen))?;
        if let Event::Key(key) = read().unwrap() {
            if inopen {
                match key.code {
                    KeyCode::Enter | KeyCode::Esc => {
                        inopen = false;
                        namespan = inputname.clone();
                    },
                    KeyCode::Backspace => { inputname.pop(); }
                    KeyCode::Char(c) => inputname.push(c),
                    _ => {}
                }
                continue;
            }
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Up => {
                    if fopen == false && picopen == false {
                        if selection > 0 {
                            selection -= 1;
                        }
                    } else {
                        if fopen && fselect.selected().unwrap_or(0) > 0 {
                            fselect.select(Some(fselect.selected().unwrap_or(0) - 1));
                        }
                        if picopen && picselect.selected().unwrap_or(0) > 0 {
                            picselect.select(Some(picselect.selected().unwrap_or(0) - 1));
                        }
                    }
                }
                KeyCode::Down => {
                    if fopen == false && picopen == false {
                        if selection < 3 {
                            selection += 1;
                        }
                    } else {
                        if fopen && fselect.selected().unwrap_or(0) + 1 < files.len() {
                            fselect.select(Some(fselect.selected().unwrap_or(0) + 1));
                        }
                        if picopen && picselect.selected().unwrap_or(0) + 1 < picfiles.len() {
                            picselect.select(Some(picselect.selected().unwrap_or(0) + 1));
                        }
                    }
                }
                KeyCode::Left => {
                    if fopen {
                        path.push("..");
                        files = read_folder(&path);
                        fselect.select(Some(0));
                    }
                    if picopen {
                        picdir.push("..");
                        picfiles = read_folder(&picdir);
                        picselect.select(Some(0));
                    }
                }
                KeyCode::Right => {
                    if fopen {
                        let i = fselect.selected().unwrap_or(0);
                        if i < files.len() {
                            let new_path = path.join(&files[i]);
                            if new_path.is_dir() {
                                path = new_path;
                                files = read_folder(&path);
                                fselect.select(Some(0));
                            }
                        }
                    }
                    if picopen {
                        let i = picselect.selected().unwrap_or(0);
                        if i < picfiles.len() {
                            let new_path = picdir.join(&picfiles[i]);
                            if new_path.is_dir() {
                                picdir = new_path;
                                picfiles = read_folder(&picdir);
                                picselect.select(Some(0));
                            }
                        }
                    }
                }
                KeyCode::Enter => {
                    if fopen {
                        let i = fselect.selected().unwrap_or(0);
                        if i < files.len() {
                            fpath = path.join(&files[i]).to_string_lossy().to_string();
                        }
                        fopen = false;
                    } else if picopen {
                        let i = picselect.selected().unwrap_or(0);
                        if i < picfiles.len() {
                            picpath = picdir.join(&picfiles[i]).to_string_lossy().to_string();
                        }
                        picopen = false;
                    } else {
                        match selection {
                            0 => fopen = !fopen,
                            1 => inopen = !inopen,
                            2 => picopen = !picopen,
                            3 => {
                                if !fpath.is_empty() && !inputname.is_empty() {
                                    create_file(&fpath, &inputname, &picpath)?;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }        
                _ => {}
            }
        }
    }
    Ok(())
}

fn frames(frame: &mut Frame, selection: usize, fopen: bool, picopen: bool, mut fselect: ListState, mut picselect: ListState, files: &Vec<String>, fpath: &String, picfiles: &Vec<String>, picpath: &String, inputname: String, namespan: String, inopen: bool) {
    
    let [layout0, layout1, layout2, layout3, layout4] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Percentage(100)
    ]).areas(frame.area());

    let [targetfile, filepath] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50)
    ]).areas(layout0); 
    let [name, names] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50)
    ]).areas(layout1); 
    let [targetpicture, picturepath] = Layout::horizontal([
        Constraint::Percentage(50),
        Constraint::Percentage(50)
    ]).areas(layout2); 

    frame.render_widget(Block::new().title(Span::styled("Target File", Style::new().bg(if selection == 0 { Color::Gray } else { Color::Reset }))), targetfile);
    frame.render_widget(Block::new().title(Span::styled(fpath.as_str(), Style::new().bg(Color::LightCyan))), filepath);

    frame.render_widget(Block::new().title(Span::styled("Name", Style::new().bg(if selection == 1 { Color::Gray } else { Color::Reset }))), name);
    frame.render_widget(Block::new().title(Span::styled(namespan.as_str(), Style::new().bg(Color::LightCyan))), names);
    
    frame.render_widget(Block::new().title(Span::styled("Picture (optional)", Style::new().bg(if selection == 2 { Color::Gray } else { Color::Reset }))), targetpicture);
    frame.render_widget(Block::new().title(Span::styled(picpath.as_str(), Style::new().bg(Color::LightCyan))), picturepath);
    
    frame.render_widget(Block::new().title(Span::styled("Done", Style::new().bg(if selection == 3 { Color::Gray } else { Color::Reset }))), layout3);
    frame.render_widget(Block::new().title("press 'q' to quit | ▲ / ▼ | ◀ / ▶ | Enter").title_alignment(Alignment::Center), layout4);
    
    
    
    let allffile: Vec<ListItem> = files.iter().map(|f| ListItem::new(f.as_str())).collect();
    let allpic: Vec<ListItem> = picfiles.iter().map(|f| ListItem::new(f.as_str())).collect();
    
    let listfile = List::new(allffile)
        .block(Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Line::from("file choose").centered())
        .title_bottom(Line::from("▲ / ▼").left_aligned())
        .title_bottom(Line::from("Enter").centered())
        .title_bottom(Line::from("◀ / ▶").right_aligned()))
        .highlight_style(Style::new().reversed());
    let piclistfile = List::new(allpic)
        .block(Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Line::from("picture choose").centered())
        .title_bottom(Line::from("▲ / ▼").left_aligned())
        .title_bottom(Line::from("Enter").centered())
        .title_bottom(Line::from("◀ / ▶").right_aligned()))
        .highlight_style(Style::new().reversed());

    let areafile = Rect::new(20, 0, 35, 10);
    
    if selection == 0 && fopen {
        frame.render_stateful_widget(listfile, areafile, &mut fselect);
    }
    
    if selection == 1 && inopen {
        let inputblock = Block::bordered().title(Line::from(Span::styled("input name", Style::new().bg(Color::LightCyan))).centered());
        let inputarea = Rect::new(20, 0, 35, 3);
        frame.render_widget(Paragraph::new(inputname.as_str()).block(inputblock).bg(Color::Reset), inputarea);
    }

    if selection == 2 && picopen {
        frame.render_stateful_widget(piclistfile, areafile, &mut picselect);
    }
}