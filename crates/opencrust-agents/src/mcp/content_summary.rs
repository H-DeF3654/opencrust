use rmcp::model::{PromptMessageContent, RawContent, RawResource, ResourceContents};

pub(super) fn summarize_raw_content(content: &RawContent) -> String {
    match content {
        RawContent::Text(text_content) => text_content.text.to_string(),
        RawContent::Image(image) => {
            format!(
                "[image: mime={}; base64_chars={}]",
                image.mime_type.as_str(),
                image.data.len()
            )
        }
        RawContent::Resource(resource) => {
            summarize_embedded_resource_contents(&resource.resource)
        }
        RawContent::Audio(audio) => {
            format!(
                "[audio: mime={}; base64_chars={}]",
                audio.mime_type.as_str(),
                audio.data.len()
            )
        }
        RawContent::ResourceLink(resource) => summarize_resource_link(resource),
    }
}

pub(super) fn summarize_prompt_message_content(content: &PromptMessageContent) -> String {
    match content {
        PromptMessageContent::Text { text } => text.clone(),
        PromptMessageContent::Image { image } => {
            format!(
                "[image: mime={}; base64_chars={}]",
                image.raw.mime_type.as_str(),
                image.raw.data.len()
            )
        }
        PromptMessageContent::Resource { resource } => {
            summarize_embedded_resource_contents(&resource.raw.resource)
        }
        PromptMessageContent::ResourceLink { link } => summarize_resource_link(&link.raw),
    }
}

pub(super) fn summarize_resource_contents(resource: &ResourceContents) -> String {
    summarize_resource_contents_with_label("resource", resource)
}

fn summarize_embedded_resource_contents(resource: &ResourceContents) -> String {
    summarize_resource_contents_with_label("embedded resource", resource)
}

fn summarize_resource_contents_with_label(label: &str, resource: &ResourceContents) -> String {
    match resource {
        ResourceContents::TextResourceContents {
            uri,
            mime_type,
            text,
            ..
        } => {
            let header = format!(
                "[{label}: uri={uri}; mime={}]",
                mime_type.as_deref().unwrap_or("unknown")
            );
            if text.is_empty() {
                header
            } else {
                format!("{header}\n{text}")
            }
        }
        ResourceContents::BlobResourceContents {
            uri,
            mime_type,
            blob,
            ..
        } => format!(
            "[{label}: uri={uri}; mime={}; encoding=base64; chars={}]",
            mime_type.as_deref().unwrap_or("unknown"),
            blob.len()
        ),
    }
}

fn summarize_resource_link(resource: &RawResource) -> String {
    let label = resource.title.as_deref().unwrap_or(resource.name.as_str());
    let mut summary = format!(
        "[resource link: {label}; uri={}; mime={}",
        resource.uri.as_str(),
        resource.mime_type.as_deref().unwrap_or("unknown")
    );

    if label != resource.name.as_str() {
        summary.push_str(&format!("; name={}", resource.name.as_str()));
    }
    if let Some(size) = resource.size {
        summary.push_str(&format!("; size_bytes={size}"));
    }
    if let Some(description) = resource.description.as_deref() {
        summary.push_str(&format!("; description={description}"));
    }

    summary.push(']');
    summary
}

#[cfg(test)]
mod tests {
    use rmcp::model::{
        Annotated, PromptMessageContent, RawAudioContent, RawContent, RawEmbeddedResource,
        RawResource, ResourceContents,
    };

    use super::{
        summarize_prompt_message_content, summarize_raw_content, summarize_resource_contents,
    };

    #[test]
    fn summarizes_embedded_text_tool_output() {
        let content = RawContent::embedded_text("file:///notes.md", "# hello");

        assert_eq!(
            summarize_raw_content(&content),
            "[embedded resource: uri=file:///notes.md; mime=text]\n# hello"
        );
    }

    #[test]
    fn summarizes_image_tool_output() {
        let content = RawContent::image("aGVsbG8=", "image/png");

        assert_eq!(
            summarize_raw_content(&content),
            "[image: mime=image/png; base64_chars=8]"
        );
    }

    #[test]
    fn summarizes_audio_tool_output() {
        let content = RawContent::Audio(RawAudioContent {
            data: "YWJjZA==".to_string(),
            mime_type: "audio/wav".to_string(),
        });

        assert_eq!(
            summarize_raw_content(&content),
            "[audio: mime=audio/wav; base64_chars=8]"
        );
    }

    #[test]
    fn summarizes_resource_reads_without_text() {
        let resource = ResourceContents::BlobResourceContents {
            uri: "file:///plot.png".to_string(),
            mime_type: Some("image/png".to_string()),
            blob: "aGVsbG8=".to_string(),
            meta: None,
        };

        assert_eq!(
            summarize_resource_contents(&resource),
            "[resource: uri=file:///plot.png; mime=image/png; encoding=base64; chars=8]"
        );
    }

    #[test]
    fn summarizes_prompt_resource_links() {
        let content = PromptMessageContent::ResourceLink {
            link: Annotated::new(
                RawResource::new("file:///guide.md", "guide")
                    .with_mime_type("text/markdown")
                    .with_description("Getting started"),
                None,
            ),
        };

        assert_eq!(
            summarize_prompt_message_content(&content),
            "[resource link: guide; uri=file:///guide.md; mime=text/markdown; description=Getting started]"
        );
    }

    #[test]
    fn summarizes_prompt_embedded_resources() {
        let content = PromptMessageContent::Resource {
            resource: Annotated::new(
                RawEmbeddedResource {
                    meta: None,
                    resource: ResourceContents::TextResourceContents {
                        uri: "file:///summary.txt".to_string(),
                        mime_type: Some("text/plain".to_string()),
                        text: "important context".to_string(),
                        meta: None,
                    },
                },
                None,
            ),
        };

        assert_eq!(
            summarize_prompt_message_content(&content),
            "[embedded resource: uri=file:///summary.txt; mime=text/plain]\nimportant context"
        );
    }
}
