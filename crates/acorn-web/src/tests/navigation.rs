//! What stays when the page changes.
use crate::oakley::keep_running;
use crate::ui::FramedRoute;
use alloc::rc::Rc;
use core::cell::Cell;
use dioxus::core::current_scope_id;
use dioxus::prelude::*;

#[test]
fn test_every_address_is_drawn_in_the_same_frame() {
    let dom = VirtualDom::new(|| rsx! {});
    let [first, others @ ..] = dom.in_scope(ScopeId::ROOT, || {
        ["/", "/review", "/graph", "/planning", "/dashboard", "/no/such/page"]
            .map(|address| address.parse::<FramedRoute>().expect("an address").render(0).expect("a frame").template)
    });
    assert!(others.iter().all(|frame| *frame == first));
}
#[test]
fn test_kept_task_belongs_to_the_app_and_not_to_the_component_that_starts_it() {
    #[component]
    fn Starter(found: Rc<Cell<Option<ScopeId>>>) -> Element {
        use_hook(|| keep_running(async move { found.set(Some(current_scope_id())) }));
        rsx! {}
    }
    let found = Rc::new(Cell::new(None));
    let mut dom = VirtualDom::new_with_props(|found: Rc<Cell<Option<ScopeId>>>| rsx! { Starter { found } }, Rc::clone(&found));
    dom.rebuild_in_place();
    dom.render_immediate_to_vec();
    assert_eq!(found.get(), Some(ScopeId::APP));
}
