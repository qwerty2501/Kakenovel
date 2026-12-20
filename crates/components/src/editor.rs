use gpui_kit::AppContext;
use rope::Rope;

pub struct Editor {
    editor: gpui_kit::Entity<gpui_kit::component::input::EditorState>,
}

impl Editor {
    pub fn new(
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<gpui_kit::component::input::EditorState>,
    ) -> Self {
        Self {
            editor: cx.new(|cx| {
                gpui_kit::component::input::EditorState::new(window, cx).line_number(true)
            }),
        }
    }
}

impl gpui_kit::Render for Editor {
    fn render(
        &mut self,
        _: &mut gpui_kit::Window,
        _: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        gpui_kit::component::input::Editor::new(&self.editor)
    }
}

struct NovelHighlighter {}

impl gpui_kit::component::input::InputHighlighter for NovelHighlighter {
    fn language(&self) -> gpui_kit::SharedString {
        "novel".into()
    }
    fn update(
        &mut self,
        edit: Option<gpui_kit::base::input::InputEdit>,
        text: &Rope,
        folding: bool,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<gpui_kit::base::input::EditorState>,
    ) {
        unimplemented!()
    }
    fn styles(
        &self,
        range: &std::ops::Range<usize>,
        resolver: &dyn gpui_kit::base::input::HighlightStyleResolver,
    ) -> Vec<(std::ops::Range<usize>, gpui_kit::HighlightStyle)> {
        unimplemented!()
    }
    fn fold_ranges(&self, text: &Rope) -> Vec<gpui_kit::base::input::FoldRange> {
        vec![]
    }
}
