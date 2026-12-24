// `DebugHudMixin`: the roll after "Facing".
fn barrel_roll_debug(section: String, lines: &mut Vec<String>) -> String {
    let roll = mod_do_a_barrel_roll::state().player.roll;
    if let Some(line) = lines.iter_mut().find(|l| l.starts_with("Facing: ")) {
        let end = line.len() - 1;
        line.insert_str(end, &format!(" / {roll:.1}"));
    }
    section
}
