use super::*;

#[test]
fn branches_are_found_by_word_or_title_and_the_pages_start_unfolded() {
    assert_eq!(Branch::from_name("masters"), Some(Branch::Masters));
    assert_eq!(Branch::from_name(" Line Ends "), Some(Branch::LineEnds));
    assert_eq!(Branch::from_name("nothing"), None);
    let state = ExplorerState::default();
    assert!(state.is_open(Branch::ForegroundPages) && !state.is_open(Branch::Styles));
    let mut words: Vec<&str> = Branch::ALL.iter().map(|b| b.word()).collect();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), Branch::ALL.len());
}

/// F2 on a row whose name cannot be read says so, and opens no box. No person's act reaches it, so the tree here is one edit behind the drawing: its row's shape is gone.
#[test]
fn a_row_whose_name_cannot_be_read_opens_no_box_and_says_so() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let doc = app.session.document().unwrap();
    let mut tree = Tree::counted(doc, (0, 0));
    tree.lay_out(doc, 0, &|node| matches!(node, Node::Branch(Branch::ForegroundPages) | Node::Page(_) | Node::Shapes(_)));
    let line = tree.lines.iter().find(|line| matches!(line.node, Node::Shape { .. })).copied().unwrap();
    app.session
        .edit("test: the shape is gone", |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                std::sync::Arc::make_mut(page).shapes = Default::default();
            }
            Ok(())
        })
        .unwrap();
    app.ui.panes.explorer.naming = Some(Naming::new(line.node));
    let ctx = egui::Context::default();
    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 22.0));
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let t = Tokens::get(ui.ctx());
        app.explorer_name_box(ui, &t, &tree, &line, area);
    });
    out.textures_delta.clear();
    assert_eq!(app.notice(), Some("This row has no name to change."));
    assert!(app.ui.panes.explorer.naming.is_none());
}
