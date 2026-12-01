//! PDF export helpers
//!
//! This module renders Research Activity data to HTML and uses Chromium to generate a PDF output file.
use crate::{cli::CommandOptions, template::Converter};
pub(crate) use acorn::io::export::pdf::{browser_executable, initialize_page, render_html_to_pdf, PdfMargins};
use acorn::{
    io::{chart::ChartOptions, export::pdf_destination, ApiResult, InputOutput},
    util::StringConversion,
};
use acorn_host::{
    fs::{write_bytes, SafePath, TempDir},
    terminal::Label,
};
use acorn_schema::standard::rads::ResearchActivity;
use chromiumoxide::Page;
use color_eyre::eyre::{eyre, Report};
use lopdf::{dictionary, Document, Object};
use std::{
    fs::{create_dir_all, read, remove_file, OpenOptions},
    io,
    path::{absolute, Path, PathBuf},
};
use tracing::{debug, error};

const COMBINED_LIMIT: u64 = 16 * 1024 * 1024;
/// Create PDF document from Research Activity data
pub async fn create(page: &Page, options: CommandOptions, chart_options: ChartOptions) -> ApiResult<()> {
    let CommandOptions { output, .. } = options;
    let validated =
        options
            .path
            .ok_or_else(|| eyre!("Missing path for PDF export"))
            .and_then(|path| -> ApiResult<(PathBuf, PathBuf, ResearchActivity)> {
                ResearchActivity::read(path.clone())
                    .map_err(|why| {
                        error!(path = path.to_absolute_path(), "=> {} Read data for PDF export — {why}", Label::fail());
                        eyre!("Read data for PDF export — {why}")
                    })
                    .and_then(|data| {
                        let formatted = data.format_with(Some(path.clone()));
                        path.parent()
                            .map(|p| (p.to_path_buf(), formatted))
                            .ok_or_else(|| {
                                error!(
                                    path = path.to_absolute_path(),
                                    "=> {} Cannot resolve parent directory for PDF export input",
                                    Label::fail()
                                );
                                eyre!("Cannot resolve parent directory for PDF export input")
                            })
                            .map(|(parent, formatted)| (path, parent, formatted))
                    })
            });
    let rendered = validated.and_then(|(path, parent, data)| {
        chart_options.render(data.aspect.as_ref()).and_then(|aspect_chart| {
            data.to_html(aspect_chart.as_deref())
                .map(|content| (path, parent, data, content.to_string()))
        })
    });
    match rendered {
        | Ok((path, parent, data, content)) => {
            let index_path = absolute(parent.join("index.html"))
                .map_err(|why| {
                    error!(
                        path = path.to_absolute_path(),
                        "=> {} Resolve temporary index path — {why}",
                        Label::fail()
                    );
                    why
                })
                .ok();
            let mut created_index = false;
            if let Some(ref index) = index_path {
                let can_navigate = match OpenOptions::new().write(true).create_new(true).open(index) {
                    | Ok(_) => {
                        created_index = true;
                        true
                    }
                    | Err(why) if why.kind() == io::ErrorKind::AlreadyExists => true,
                    | Err(why) => {
                        error!(path = index.to_absolute_path(), "=> {} Create temporary index — {why}", Label::fail());
                        false
                    }
                };
                if can_navigate {
                    let _goto = page.goto(format!("file://{}", index.display())).await;
                }
            }
            let result = match output {
                | Some(output_dir) => match create_dir_all(output_dir.clone()) {
                    | Ok(_) => {
                        let id = data.meta.identifier;
                        let output_path = SafePath::new(format!("{id}.pdf"))
                            .map_err(Into::<color_eyre::Report>::into)
                            .and_then(|path| path.materialize_under(&output_dir).map_err(Into::into))
                            .and_then(|path| absolute(path).map_err(Into::into));
                        match output_path {
                            | Ok(output_path) => {
                                debug!(path = output_path.to_absolute_path(), "=> {} Output", Label::using());
                                render_html_to_pdf(page, &content, &output_path, PdfMargins::FullBleed).await
                            }
                            | Err(why) => Err(eyre!("Failed to resolve PDF output path — {why}")),
                        }
                    }
                    | Err(err) => {
                        error!("=> {} Create directory — {err}", Label::fail());
                        Err(eyre!("Failed to create output directory for PDF — {err}"))
                    }
                },
                | None => Err(eyre!("Missing output directory for PDF export")),
            };
            if created_index {
                if let Some(index) = &index_path {
                    let _remove = remove_file(index);
                }
            }
            result
        }
        | Err(e) => Err(e),
    }
}
/// Render activity fact sheets separately and preserve their page trees in one bounded PDF.
pub async fn create_combined(page: &Page, paths: Vec<PathBuf>, output: &Path, chart: ChartOptions) -> ApiResult<()> {
    let staging = if paths.is_empty() || paths.len() > 500 {
        Err(eyre!("Combined PDF requires 1–500 activities"))
    } else {
        TempDir::create("acorn-combined-pdf").map_err(Into::into)
    };
    match staging {
        | Ok(staging) => {
            let mut generated = Vec::new();
            let mut total = 0u64;
            let mut result = Ok(());
            for (index, path) in paths.into_iter().enumerate() {
                if result.is_ok() {
                    let folder = staging.path().join(index.to_string());
                    let options = CommandOptions::init().path(path.clone()).output(folder.clone()).build();
                    result = create(page, options, chart).await.and_then(|()| {
                        pdf_destination(&path, &folder).and_then(|artifact| {
                            artifact.metadata().map_err(Into::into).and_then(|metadata| {
                                total = total.saturating_add(metadata.len());
                                if total > COMBINED_LIMIT {
                                    Err(eyre!("Combined PDF inputs exceed 16 MiB"))
                                } else {
                                    generated.push(artifact);
                                    Ok(())
                                }
                            })
                        })
                    });
                }
            }
            result.and_then(|()| merge_generated(&generated)).and_then(|bytes| {
                create_dir_all(output)
                    .map_err(Into::into)
                    .and_then(|()| write_bytes(output.join("acorn-combined.pdf"), &bytes).map_err(Into::into))
            })
        }
        | Err(why) => Err(why),
    }
}
fn merge_generated(paths: &[PathBuf]) -> ApiResult<Vec<u8>> {
    let mut merged = Document::with_version("1.7");
    let root = merged.add_object(dictionary! { "Type" => "Pages", "Kids" => Vec::<Object>::new(), "Count" => 0 });
    let assembled = paths.iter().try_fold((Vec::new(), 0usize), |(mut children, count), path| {
        read(path)
            .map_err(Into::<Report>::into)
            .and_then(|bytes| Document::load_mem(&bytes).map_err(Into::into))
            .and_then(|mut document| {
                document.renumber_objects_with(merged.max_id.saturating_add(1));
                let pages = document.get_pages().len();
                document
                    .catalog()
                    .and_then(|catalog| catalog.get(b"Pages"))
                    .and_then(Object::as_reference)
                    .map_err(Into::into)
                    .and_then(|pages_root| {
                        if pages == 0 {
                            Err(eyre!("A generated PDF contains no pages"))
                        } else {
                            document
                                .get_object_mut(pages_root)
                                .and_then(Object::as_dict_mut)
                                .map(|tree| tree.set("Parent", root))
                                .map_err(Into::into)
                                .map(|()| {
                                    children.push(Object::Reference(pages_root));
                                    merged.max_id = document.max_id;
                                    merged.objects.extend(document.objects);
                                    (children, count.saturating_add(pages))
                                })
                        }
                    })
            })
    });
    assembled.and_then(|(children, count)| {
        merged.objects.insert(
            root,
            Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => children, "Count" => i64::try_from(count).unwrap_or(i64::MAX) }),
        );
        let catalog = merged.add_object(dictionary! { "Type" => "Catalog", "Pages" => root });
        merged.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        merged.save_to(&mut bytes).map_err(Into::into).and_then(|()| {
            if bytes.is_empty() || bytes.len() as u64 > COMBINED_LIMIT {
                Err(eyre!("Combined PDF exceeds 16 MiB"))
            } else {
                Ok(bytes)
            }
        })
    })
}

#[cfg(test)]
mod tests;
