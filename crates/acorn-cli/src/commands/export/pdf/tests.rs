use super::*;
use lopdf::Stream;

#[test]
fn test_combined_pdf_preserves_order_and_inherited_page_geometry() {
    let folder = TempDir::create("combined-pdf-test").unwrap();
    let paths = [400i64, 600].into_iter().enumerate().map(|(index, width)| {
        let mut document = Document::with_version("1.7");
        let pages = document.new_object_id();
        let content = document.add_object(Stream::new(dictionary! {}, format!("page-{index}").into_bytes()));
        let page = document.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "Contents" => content });
        document.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![Object::Reference(page)], "Count" => 1, "MediaBox" => vec![0.into(), 0.into(), width.into(), 792.into()] }));
        let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        document.trailer.set("Root", catalog);
        let path = folder.path().join(format!("{index}.pdf"));
        document.save(&path).unwrap();
        path
    }).collect::<Vec<_>>();
    let bytes = merge_generated(&paths).unwrap();
    let merged = Document::load_mem(&bytes).unwrap();
    let pages = merged.get_pages();
    assert_eq!(pages.len(), 2);
    for ((index, page), width) in pages.into_values().enumerate().zip([400i64, 600]) {
        assert_eq!(merged.get_page_content(page).trim_ascii_end(), format!("page-{index}").as_bytes());
        let parent = merged
            .get_object(page)
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"Parent")
            .unwrap()
            .as_reference()
            .unwrap();
        let geometry = merged
            .get_object(parent)
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(geometry.get(2).unwrap().as_i64().unwrap(), width);
    }
}
