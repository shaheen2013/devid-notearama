use aws_sdk_s3::primitives::ByteStream;
use base64::engine::{Engine, general_purpose::STANDARD};
use bytes::Bytes;
use evernote::note_store::{NoteFilter, NoteStoreFindNotesMetadataArgs, NoteStoreFindNotesMetadataResult, NoteStoreGetNoteArgs, NoteStoreGetNoteResult, NoteStoreListNotebooksArgs, NoteStoreListNotebooksResult, NotesMetadataList, NotesMetadataResultSpec};
use evernote::types::{self, Data, Note, Notebook};

use html5ever::serialize::{serialize, SerializeOpts};
use html5ever::tendril::TendrilSink;
use kuchikiki::parse_html;

use md5;
use mime_guess::{get_mime_extensions, Mime};
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest as Sha256Digest};
use std::{
  collections::HashMap,
  default::Default,
  io::Cursor,
  str::FromStr
};
use thrift::transport::{TBufferedReadTransport, TBufferedWriteTransport};
use thrift::protocol::{TBinaryInputProtocol, TBinaryOutputProtocol, TInputProtocol, TMessageIdentifier, TMessageType, TOutputProtocol };
use uuid::Uuid;
use xmltree::{Element as XmlElement, EmitterConfig, XMLNode};


use crate::config_env::AWS_S3_BUCKET;
use crate::error::NotearamaWebError;
use crate::utilities::antivirus::ClamavSocket;
use crate::utilities::aws_s3::S3Client;


// STRUCTS ////////////////////////////////////////////////////////////////////////////////////////


pub struct NotearamaNoteStoreSyncClient {
  pub access_token: String,
  pub sequence_number: i32,
  pub o_buff: Vec<u8>,
  pub store_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NotebookForList {
  pub guid: String,
  pub name: String,
  pub platform_created: u64,
  pub platform_updated: u64,
}


// FROM types_to_html
#[derive(Clone, Debug)]
pub struct NotearamaNoteDocument {
  pub root: XmlElement,
}


#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EvernoteToProcess {
  pub guid: Uuid,
  pub title: String,
  pub content: String,
  pub created: i64,
  pub updated: i64,
  pub notebook_guid: Uuid,
  pub resources: Option<HashMap<String, NotearamaNoteResource>>,
}

#[derive(Debug)]
pub struct SubmittedNote {
  pub id: Uuid,
  pub title: String,
  pub content: String,
  pub snippet: String,
  #[allow(dead_code)]
  pub created: i64,
  #[allow(dead_code)]
  pub updated: i64,
  #[allow(dead_code)]
  pub notebook_guid: Uuid,
  pub css_file_url: Option<String>,
  pub css_file_hash: Option<String>,
  pub note_url: String,
}


#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NotearamaNoteResource {
  pub data: NotearamaNoteResourceData,
  pub mime: String,
  pub width: Option<i16>,
  pub height: Option<i16>,
  pub duration: Option<i16>,
  pub original_file_name: String,
}

#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NotearamaNoteResourceData {
  pub body_hash: NotearamaNoteResourceBodyHash, // 'file_name' maps to <en-media hash=\"b9854e9ce17cb2f2f2b384c626275dec\"
  pub size: i32,
  pub body: Vec<u8>,
}

#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NotearamaNoteResourceBodyHash {
  pub content_hash: String,
  pub file_name: String,
}

#[derive(Debug)]
pub struct NotearamaNoteCssDocument {
    pub content: Vec<String>,
    pub document: String,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// IMPL ///////////////////////////////////////////////////////////////////////////////////////////


impl NotearamaNoteStoreSyncClient {
  pub fn new(access_token: &str, store_url: &str) -> Self {
    NotearamaNoteStoreSyncClient { access_token: access_token.to_string(), sequence_number: 0 , o_buff: Vec::new(), store_url: store_url.to_string() }
  }
  //   fn notearama_list_notebooks(&mut self, authentication_token: String) -> thrift::Result<Vec<types::Notebook>> {
  pub fn increment_sequence(&mut self) -> i32 { self.sequence_number += 1; self.sequence_number }

  pub async fn list_notebooks(&mut self, client: &Client) -> thrift::Result<Vec<types::Notebook>> {
    self.increment_sequence();
    let message_ident = TMessageIdentifier::new("listNotebooks", TMessageType::Call, self.sequence_number);
    let call_args = NoteStoreListNotebooksArgs { authentication_token: self.access_token.clone() };

    let transport = TBufferedWriteTransport::new(&mut self.o_buff);
    let mut o_prot = TBinaryOutputProtocol::new(transport, true);
    o_prot.write_message_begin(&message_ident)?;

    call_args.write_to_out_protocol(&mut o_prot)?;
    o_prot.write_message_end()?;
    let _ = o_prot.flush();

    let thrift_res = client.post(&self.store_url)
      .header("Content-Type", "application/x-thrift")
      .body(self.o_buff.clone())
      .timeout(std::time::Duration::from_secs(30))
      .send()
      .await
      .map_err(|e| thrift::Error::Transport(thrift::TransportError::new(thrift::TransportErrorKind::Unknown, format!("HTTP request failed: {}", e))))?;

    let body: Bytes = thrift_res.bytes().await
      .map_err(|e| thrift::Error::Transport(thrift::TransportError::new(thrift::TransportErrorKind::Unknown, format!("Failed to read response body: {}", e))))?;

    let reader = &body[..];
    let transport = TBufferedReadTransport::new(reader);
    let mut i_prot = TBinaryInputProtocol::new(transport, true);

    let message_ident = i_prot.read_message_begin()?;
    if message_ident.message_type == TMessageType::Exception {
        let remote_error = thrift::Error::read_application_error_from_in_protocol(&mut i_prot)?;
        i_prot.read_message_end()?;
        return Err(thrift::Error::Application(remote_error));
    }

    let result = NoteStoreListNotebooksResult::read_from_in_protocol(&mut i_prot)?;
    i_prot.read_message_end()?;
    let notebooks = result.ok_or()?;

    self.o_buff.clear(); // Empty that buffer!!

    Ok(notebooks)
  }


  pub async fn find_notes_metadata(&mut self, client: &Client, filter: NoteFilter, offset: i32, max_notes: i32, result_spec: NotesMetadataResultSpec) -> thrift::Result<NotesMetadataList> {
        self.increment_sequence();
        let message_ident = TMessageIdentifier::new("findNotesMetadata", TMessageType::Call, self.sequence_number);
        let call_args = NoteStoreFindNotesMetadataArgs { authentication_token: self.access_token.clone(), filter, offset, max_notes, result_spec };

        let transport = TBufferedWriteTransport::new(&mut self.o_buff);
        let mut o_prot = TBinaryOutputProtocol::new(transport, true);
        o_prot.write_message_begin(&message_ident)?;
        call_args.write_to_out_protocol(&mut o_prot)?;

        o_prot.write_message_end()?;
        let _ = o_prot.flush();


        let thrift_res = client.post(&self.store_url)
          .header("Content-Type", "application/x-thrift")
          .body(self.o_buff.clone())
          .send()
          .await.unwrap();

        let body: Bytes = thrift_res.bytes().await.unwrap();

        let reader = &body[..];
        let transport = TBufferedReadTransport::new(reader);
        let mut i_prot = TBinaryInputProtocol::new(transport, true);

        let message_ident = i_prot.read_message_begin()?;
        if message_ident.message_type == TMessageType::Exception {
            let remote_error = thrift::Error::read_application_error_from_in_protocol(&mut i_prot)?;
            i_prot.read_message_end()?;
            return Err(thrift::Error::Application(remote_error));
        }

        let result = NoteStoreFindNotesMetadataResult::read_from_in_protocol(&mut i_prot)?;
        i_prot.read_message_end()?;
        let meta_data_list = result.ok_or()?;

        self.o_buff.clear();

        Ok(meta_data_list)
  }


  pub async fn get_note(&mut self, client: &Client, guid: &str) -> thrift::Result<Note> {
        self.increment_sequence();
        let message_ident = TMessageIdentifier::new("getNote", TMessageType::Call, self.sequence_number);
        let call_args = NoteStoreGetNoteArgs { authentication_token: self.access_token.clone(), guid: guid.to_string(), with_content: true, with_resources_data: true,with_resources_alternate_data: false, with_resources_recognition: true };

        let transport = TBufferedWriteTransport::new(&mut self.o_buff);
        let mut o_prot = TBinaryOutputProtocol::new(transport, true);
        o_prot.write_message_begin(&message_ident)?;
        call_args.write_to_out_protocol(&mut o_prot)?;

        o_prot.write_message_end()?;
        let _ = o_prot.flush();


        let thrift_res = client.post(&self.store_url)
          .header("Content-Type", "application/x-thrift")
          .body(self.o_buff.clone())
          .send()
          .await.unwrap();

        let body: Bytes = thrift_res.bytes().await.unwrap();

        let reader = &body[..];
        let transport = TBufferedReadTransport::new(reader);
        let mut i_prot = TBinaryInputProtocol::new(transport, true);

        let message_ident = i_prot.read_message_begin()?;
        if message_ident.message_type == TMessageType::Exception {
            let remote_error = thrift::Error::read_application_error_from_in_protocol(&mut i_prot)?;
            i_prot.read_message_end()?;
            return Err(thrift::Error::Application(remote_error));
        }

        let result = NoteStoreGetNoteResult::read_from_in_protocol(&mut i_prot)?;
        i_prot.read_message_end()?;
        let note = result.ok_or()?;

        self.o_buff.clear();

        Ok(note)
  }


}

impl From<Notebook> for NotebookForList {
  fn from(notebook: Notebook) -> Self {
    let guid = match notebook.guid {
      Some(g) => g.clone(),
      None => {
        return NotebookForList { guid: "_".to_string(), name: "_".to_string(), platform_created: 0, platform_updated: 0 };
      }
    };

    let name = match notebook.name {
      Some(n) => n.clone(),
      None => {
        return NotebookForList { guid: "_".to_string(), name: "_".to_string(), platform_created: 0, platform_updated: 0 };
      }
    };

    let platform_created = match notebook.service_created {
      Some(sc) => sc as u64,
      None => {
        return NotebookForList { guid: "_".to_string(), name: "_".to_string(), platform_created: 0, platform_updated: 0 };
      }
    };

    let platform_updated = match notebook.service_updated {
      Some(su) => su as u64,
      None => {
        return NotebookForList { guid: "_".to_string(), name: "_".to_string(), platform_created: 0, platform_updated: 0 };
      }
    };

    NotebookForList { guid, name, platform_created, platform_updated }
  }
}









impl NotearamaNoteDocument {
  pub fn new(content: &str) -> Self {
    // First replace the unicode no-break-space with the HTML Entity. (A concern with codeblocks)
    //let content_processed = content.replace('\u{00A0}', "&nbsp;");
    println!("in NotearamaNoteDocument::new");
    println!("content: {:?}", content);
    // Handle empty or malformed content gracefully
    if content.trim().is_empty() {
      eprintln!("Warning: Empty ENEX content, creating minimal document");
      let mut cursor = std::io::Cursor::new("<div></div>");
      let root = XmlElement::parse(&mut cursor).expect("Failed to parse minimal XML");
      return Self { root };
    }
    
    let mut cursor = std::io::Cursor::new(content);
    let root = match XmlElement::parse(&mut cursor) {
      Ok(root) => root,
      Err(e) => {
        eprintln!("Warning: Failed to parse ENEX content: {:?}, creating minimal document", e);
        let mut cursor = std::io::Cursor::new("<div></div>");
        XmlElement::parse(&mut cursor).expect("Failed to parse minimal XML")
      }
    };
    Self { root }
  }


  pub fn remove_tags(&mut self) {
      Self::remove_task_tags(&mut self.root);
  }

  fn remove_task_tags(elem: &mut XmlElement) {
      // Recurse into children first
      for child in elem.children.iter_mut() {
          if let XMLNode::Element(child_elem) = child {
              Self::remove_task_tags(child_elem);
          }
      }

      // Remove matching child elements *after* recursion
      elem.children.retain(|child| {
          match child {
              XMLNode::Element(el) => {
                  match el.attributes.get("style") {
                      Some(style_val) => !style_val.contains("--en-task-group"),
                      None => true,
                  }
              }
              _ => true, // Keep text nodes, comments, etc.
          }
      });
  }


  pub fn remove_todos(&mut self) {
      Self::remove_todo_tags(&mut self.root);
  }

  fn remove_todo_tags(elem: &mut XmlElement) {
      // Recurse into children first
      for child in elem.children.iter_mut() {
          if let XMLNode::Element(child_elem) = child {
              Self::remove_todo_tags(child_elem);
          }
      }

      // Remove matching child elements *after* recursion
      elem.children.retain(|child| {
          match child {
              XMLNode::Element(el) => {
                  match el.attributes.get("style") {
                      Some(style_val) => !style_val.contains("--en-todo"),
                      None => true,
                  }
              }
              _ => true, // Keep text nodes, comments, etc.
          }
      });
  }

    pub fn transform_todos(&mut self) {
        Self::transform_todo_tags(&mut self.root);
    }

    fn transform_todo_tags(elem: &mut XmlElement) {
        // Recurse first
        for child in elem.children.iter_mut() {
            if let XMLNode::Element(child_elem) = child {
                Self::transform_todo_tags(child_elem);
            }
        }

        // Check if this element is a <ul> with --en-todo:true;
        let is_todo_list = elem.name == "ul"
            && elem
                .attributes
                .get("style")
                .map_or(false, |s| s.contains("--en-todo:true"));

        if is_todo_list {
            elem.attributes.insert("class".into(), "en-todo-list".into());

            let mut new_children = Vec::new();

            for li_node in elem.children.iter() {
                if let XMLNode::Element(li_elem) = li_node {
                    if li_elem.name != "li" {
                        continue;
                    }

                    // Determine if the li is checked
                    let checked = li_elem
                        .attributes
                        .get("style")
                        .map_or(false, |s| s.contains("--en-checked:true"));

                    // Extract the <div> inside the <li>, or fallback to empty
                    let label_content = li_elem
                        .children
                        .iter()
                        .find_map(|node| match node {
                            XMLNode::Element(div_elem) if div_elem.name == "div" => {
                                Some(XMLNode::Element(div_elem.clone()))
                            }
                            _ => None,
                        })
                        .unwrap_or(XMLNode::Text("".into()));

                    // Construct <input type="checkbox" [checked]>
                    let mut input_elem = XmlElement {
                        name: "input".into(),
                        attributes: {
                            let mut map = HashMap::new();
                            map.insert("type".into(), "checkbox".into());
                            if checked {
                                map.insert("checked".into(), "".into());
                            }
                            map
                        },
                        children: Vec::new(),
                        namespaces: None,
                        namespace: None,
                        prefix: None,
                    };

                    // Construct <label> with <input> + <div>
                    let label_elem = XmlElement {
                        name: "label".into(),
                        attributes: HashMap::new(),
                        children: vec![
                            XMLNode::Element(input_elem),
                            label_content.clone(),
                        ],
                        namespaces: None,
                        namespace: None,
                        prefix: None,
                    };

                    // Construct final <li class="en-todo">
                    let mut li_attributes = HashMap::new();
                    li_attributes.insert("class".into(), "en-todo".into());

                    let li_out = XmlElement {
                        name: "li".into(),
                        attributes: li_attributes,
                        children: vec![XMLNode::Element(label_elem)],
                        namespaces: None,
                        namespace: None,
                        prefix: None,
                    };

                    new_children.push(XMLNode::Element(li_out));
                }
            }

            elem.children = new_children;
        }
    }


    pub fn ensure_links_open_in_new_tab(&mut self) {
        Self::update_links(&mut self.root);
    }

    fn update_links(elem: &mut XmlElement) {
        // Recurse into children first
        for child in elem.children.iter_mut() {
            if let XMLNode::Element(child_elem) = child {
                Self::update_links(child_elem);
            }
        }

        // Modify <a> elements only if they are NOT internal-evernote-link
        if elem.name == "a" {
            let is_internal = elem
                .attributes
                .get("class")
                .map_or(false, |c| c.split_whitespace().any(|cls| cls == "internal-evernote-link"));

            if !is_internal {
                elem.attributes
                    .entry("target".into())
                    .or_insert_with(|| "_blank".into());

                elem.attributes
                    .entry("rel".into())
                    .or_insert_with(|| "noopener noreferrer".into());
            }
        }
    }




  pub fn process_codeblocks(&mut self) {
      Self::process_codeblocks_in_elem(&mut self.root);
  }

  fn process_codeblocks_in_elem(elem: &mut XmlElement) {
      for child in elem.children.iter_mut() {
          if let XMLNode::Element(child_elem) = child {
              Self::process_codeblocks_in_elem(child_elem);
          }
      }

      let mut new_children = Vec::new();

      for child in std::mem::take(&mut elem.children) {
          match child {
              XMLNode::Element(mut e) => {
                  if let Some(style) = e.attributes.get("style") {
                      if style.contains("--en-codeblock") {
                          // Build codeblock
                          let mut code = XmlElement::new("code");
                          code.attributes.insert("class".to_string(), "codeblock".to_string());

                          let mut label = XmlElement::new("div");
                          label.attributes.insert("class".to_string(), "codeblock-label".to_string());
                          label.children.push(XMLNode::Text("Auto".to_string()));
                          code.children.push(XMLNode::Element(label));

                          let mut button = XmlElement::new("button");
                          button.attributes.insert("class".to_string(), "copy-btn".to_string());

                          // You can use a real XML parser for SVG if needed
                          let mut svg = XmlElement::new("svg");
                          svg.attributes.insert("class".to_string(), "copy".to_string());
                          svg.attributes.insert("xmlns".to_string(), "http://www.w3.org/2000/svg".to_string());
                          svg.attributes.insert("height".to_string(), "16px".to_string());
                          svg.attributes.insert("viewBox".to_string(), "0 -960 960 960".to_string());
                          svg.attributes.insert("width".to_string(), "16px".to_string());
                          svg.attributes.insert("fill".to_string(), "rgb(31, 31, 31)".to_string());

                          let mut path = XmlElement::new("path");
                          path.attributes.insert("d".to_string(), "M360-240q-33 0-56.5-23.5T280-320v-480q0-33 23.5-56.5T360-880h360q33 0 56.5 23.5T800-800v480q0 33-23.5 56.5T720-240H360Zm0-80h360v-480H360v480ZM200-80q-33 0-56.5-23.5T120-160v-560h80v560h440v80H200Zm160-240v-480 480Z".to_string());
                          svg.children.push(XMLNode::Element(path));

                          button.children.push(XMLNode::Element(svg));
                          button.children.push(XMLNode::Text("Copy".to_string()));
                          code.children.push(XMLNode::Element(button));

                          let mut content = XmlElement::new("div");
                          content.attributes.insert("class".to_string(), "codeblock-content".to_string());

                          // Move inner children from the original <div>
                          content.children.append(&mut e.children);

                          code.children.push(XMLNode::Element(content));

                          new_children.push(XMLNode::Element(code));
                          continue; // skip adding the original node
                      }
                  }
                  new_children.push(XMLNode::Element(e));
              }
              other => new_children.push(other),
          }
      }

      elem.children = new_children;
  }


  pub async fn process_attachments_and_media(&mut self, resources: &HashMap<String, NotearamaNoteResource>, clamav: &ClamavSocket, s3: &S3Client) -> Result<(), NotearamaWebError> {
      println!("PROCESSING ATTACHMENTS AND MEDIA");
      println!("Number of resources: {:?}", resources.len());
      
      // Print content_hash of all resources
      for (_key, resource) in resources {
          println!("Resource content_hash: {}", resource.data.body_hash.content_hash);
      }
      
      let mut replacements: Vec<(usize, XMLNode)> = Vec::new();
      println!("ROOT CHILDREN: {:?}", self.root.children);
      for (i, node) in self.root.children.iter().enumerate() {
          if let XMLNode::Element(el) = node {
            println!("element name: {:?}", el.name);
            if el.name == "en-media" {
                println!("en-media element found");
                println!("el.attributes: {:?}", el.attributes);
                  if let Some(type_str) = el.attributes.get("type") {
                    println!("type_str: {:?}", type_str);
                      if type_str.contains("image/") {
                          // Obtain the height and width for the image media
                          let mut img_style_string = "".to_string();
                          if let Some(style) = el.attributes.get("style") {
                            img_style_string = generate_style_string_for_img(&style);
                          }
                          if let Some(content_hash) = el.attributes.get("hash") {
                              if let Some(resource) = resources.get(content_hash) {
                                  // let clamav = ClamavSocket::new().await?;
                                  let file_data = &resource.data.body;

                                  let scan_result = clamav.scan_file_data(&file_data).await?;

                                  let new_node = if scan_result {
                                      let file_extension = type_str.split('/').nth(1).unwrap_or("bin");
                                      let new_filename = format!("{}.{}", resource.data.body_hash.file_name, file_extension);
                                      let remote_filename = format!("/note-content/{}", &new_filename);

                                      s3.put_file(file_data, &new_filename).await?;

                                      XmlElement {
                                          name: "img".to_string(),
                                          attributes: [
                                              ("src".to_string(), remote_filename),
                                              ("style".to_string(), img_style_string),
                                          ]
                                          .into_iter()
                                          .collect(),
                                          children: vec![],
                                          namespaces: None,
                                          namespace: None,
                                          prefix: None,
                                      }
                                  } else {
                                      XmlElement {
                                          name: "img".to_string(),
                                          attributes: [
                                              ("src".to_string(), "http://localhost:7020/note-content/94f0f430b35b348610e9ac794e1991c4108b12ef1c393198a0e5055a863efd58.svg".to_string())
                                          ]
                                          .into_iter()
                                          .collect(),
                                          children: vec![],
                                          namespaces: None,
                                          namespace: None,
                                          prefix: None,
                                      }
                                  };

                                  replacements.push((i, XMLNode::Element(new_node)));
                              }
                          }
                      } else if type_str.contains("audio/") {
                          if let Some(content_hash) = el.attributes.get("hash") {
                              if let Some(resource) = resources.get(content_hash) {
                                  let file_data = &resource.data.body;

                                  let scan_result = clamav.scan_file_data(&file_data).await?;
                                  let new_node = if scan_result {
                                      let file_extension = type_str.split('/').nth(1).unwrap_or("bin");
                                      let new_filename = format!("{}.{}", resource.data.body_hash.file_name, file_extension);
                                      let remote_filename = format!("/note-content/{}", &new_filename);

                                      s3.put_file(file_data, &new_filename).await?;

                                      let xml_str = format!("<audio class=\"enex-audio\" src=\"{}\" controls=\"true\"></audio>", remote_filename);
                                      let mut audio_element = element_from_string(&xml_str);
                                      audio_element.children.push(XMLNode::Text("".into())); // This tricks xmltree into making a non-self-closing tag!
                                      audio_element
                                  } else {
                                      XmlElement {
                                          name: "img".to_string(),
                                          attributes: [
                                              ("src".to_string(), "/note-content/94f0f430b35b348610e9ac794e1991c4108b12ef1c393198a0e5055a863efd58.svg".to_string())
                                          ]
                                          .into_iter()
                                          .collect(),
                                          children: vec![],
                                          namespaces: None,
                                          namespace: None,
                                          prefix: None,
                                      }
                                  };

                                  replacements.push((i, XMLNode::Element(new_node)));
                              }
                          }
                      } else {
                        // Process attachment.
                          if let Some(content_hash) = el.attributes.get("hash") {
                            println!("in process attachments and media");
                            println!("content_hash: {:?}", content_hash);
                            if let Some(resource) = resources.get(content_hash) {
                                println!("found resource by content_hash");
                                println!("resource: {:?}", resource);

                                let file_data = &resource.data.body;

                                let scan_result = clamav.scan_file_data(&file_data).await?;
                                let new_node = if scan_result {
                                    println!("scan_result: {:?}", scan_result);
                                    let file_extension = resource.original_file_name.split('.').nth(1).unwrap_or("bin");
                                    let new_filename = format!("{}.{}", resource.data.body_hash.file_name, file_extension);
                                    let remote_filename = format!("/note-content/{}", &new_filename);
                                    
                                    s3.put_file(file_data, &new_filename).await?;

                                    let mut a_elem = XmlElement {
                                      name: "a".to_string(),
                                      attributes: {
                                          let mut attrs = HashMap::new();
                                          attrs.insert("href".to_string(), remote_filename);
                                          attrs.insert("class".to_string(), "enex-attachment".to_string());
                                          attrs.insert("download".to_string(), "".to_string()); // boolean attr
                                          attrs
                                      },
                                      children: vec![],
                                      namespace: None,
                                      namespaces: None,
                                      prefix: None,
                                  };

                                  let svg_str = "<svg class=\"enex-attachment-icon\" xmlns=\"http://www.w3.org/2000/svg\" height=\"16px\" viewBox=\"0 -960 960 960\" width=\"16px\" fill=\"#1f1f1f\"><path d=\"M330-240q-104 0-177-73T80-490q0-104 73-177t177-73h370q75 0 127.5 52.5T880-560q0 75-52.5 127.5T700-380H350q-46 0-78-32t-32-78q0-46 32-78t78-32h370v80H350q-13 0-21.5 8.5T320-490q0 13 8.5 21.5T350-460h350q42-1 71-29.5t29-70.5q0-42-29-71t-71-29H330q-71-1-120.5 49T160-490q0 70 49.5 119T330-320h390v80H330Z\"/></svg>";
                                  let svg_elem = XmlElement::parse(svg_str.as_bytes()).expect("Failed to parse SVG");
                                  a_elem.children.push(XMLNode::Element(svg_elem));
                                  a_elem.children.push(XMLNode::Text(resource.original_file_name.clone()));

                                  a_elem
                                } else {
                                    XmlElement {
                                        name: "img".to_string(),
                                        attributes: [
                                            ("src".to_string(), "http://localhost:7020/note-content/94f0f430b35b348610e9ac794e1991c4108b12ef1c393198a0e5055a863efd58.svg".to_string()),
                                        ]
                                        .into_iter()
                                        .collect(),
                                        children: vec![],
                                        namespaces: None,
                                        namespace: None,
                                        prefix: None,
                                    }
                                };
                                println!("new_node: {:?}", new_node);
                                replacements.push((i, XMLNode::Element(new_node)));
                            }
                        }
                      }
                  }
              }
          }
      }
      println!("replacements: {:?}", replacements);
      // Apply replacements
      for (i, new_node) in replacements.into_iter().rev() {
          self.root.children.remove(i);
          self.root.children.insert(i, new_node);
      }
      println!("self.root.children: {:?}", self.root.children);
      Ok(())
  }



  pub async fn process_data_url_elements(&mut self, s3: &S3Client) -> Result<(), NotearamaWebError> {
      let mut stack = vec![&mut self.root];

      while let Some(elem) = stack.pop() {
          for child in elem.children.iter_mut() {
              if let XMLNode::Element(child_elem) = child {
                  //println!("CHILD: {:?}", child_elem);
                  stack.push(child_elem);
              }
          }

          for (_, value) in elem.attributes.iter_mut() {
              //println!("ATTR: {} and VALUE: {}", attr, value);
              if let Some(pos) = value.find("data:") {
                  // Now you can slice from that point
                  let data_url = &value[pos..];
                  //println!("SLICE: {}", data_url);

                  if let Some(extracted) = find_first_data_url(&data_url) {
                      //println!("EXTRACTED: {}", extracted);
                      let remote_filename = process_data_url(extracted, s3).await?;
                      *value = replace_data_uri(&value, &remote_filename)
                  }

              }
          }
      }
      Ok(())
  }


  pub async fn generate_css_file_from_inline_styles(&mut self, clamav: &ClamavSocket, s3: &S3Client) -> Result<(Option<String>, Option<String>), NotearamaWebError> {
    let mut class_index: usize = 0;
    let class_prefix: &str = "en";

    let mut class_name_element: String;

    let mut css = NotearamaNoteCssDocument::new();

    let mut stack = vec![&mut self.root]; // Depth-first traversal
    while let Some(elem) = stack.pop() {
        if let Some(style_str) = elem.attributes.remove("style") {
            class_index += 1;
            class_name_element = format!("{}{}", class_prefix, class_index);


            // Process style string and generate file.
            let cleaned_styles = style_str
            .split(';')
            .map(str::trim) // remove leading/trailing whitespace
            .filter(|s| !s.is_empty() && !s.contains("--en-")) // remove en-keys and empty strings
            .collect::<Vec<_>>();

            if cleaned_styles.len() > 0 {
                css.open_class(&class_name_element);

                for style in cleaned_styles {
                    css.insert_style_into_class(&style);
                }

                css.close_class();

                elem.attributes
                    .entry("class".to_string())
                    .and_modify(|existing| {
                        existing.push(' ');
                        existing.push_str(&class_name_element);
                    })
                    .or_insert(class_name_element);
            }
        }

        // Push children in reverse to maintain document order
        for child in elem.children.iter_mut().rev() {
            if let XMLNode::Element(child_elem) = child {
                stack.push(child_elem);
            }
        }
    }


    css.finalize_document();
    // println!("CSS DOC: {}", css.document);
    let css_filename_hash: Option<String> = css.generate_remote_filename();
    let css_integrity_hash: Option<String> = css.generate_integrity_sha256_hash();


    if css.document.len() > 0 {
        // Scan and send to s3
        let scan_result = clamav.scan_file_data(&css.document.as_bytes()).await?;

        if scan_result {
            let new_filename = css.generate_filename_sha256_hash().unwrap();

            let s3_byte_stream = ByteStream::from(css.document.clone().into_bytes());
            let _ = s3.client
                .put_object()
                .bucket(&(*AWS_S3_BUCKET))
                .key(&new_filename)
                .body(s3_byte_stream)
                .send()
                .await;
        }
    }

    // Return
    Ok((css_filename_hash, css_integrity_hash))
  }


  pub fn process_evernote_internal_links(&mut self) {
      let mut stack = vec![&mut self.root];

      while let Some(elem) = stack.pop() {
          for child in elem.children.iter_mut() {
              if let XMLNode::Element(child_elem) = child {
                  stack.push(child_elem);
              }
          }

          for (_attr, value) in elem.attributes.iter_mut() {
              //println!("ATTR: {} and VALUE: {}", attr, value);
              if value.contains("evernote://") {
                  // extract the note GUID from the url.
                  let note_guid = extract_note_guid(&value).unwrap();
                  let notebook_guid = extract_notebook_guid(&value).unwrap();
                  let new_url: String = format!("/internal-links/notebook/{}/note/{}", notebook_guid, note_guid);
                  println!("NEW URL: {}", new_url);
                  *value = new_url;

                  elem.attributes
                      .entry("class".to_string())
                      .and_modify(|existing| {
                          if !existing.contains("internal-evernote-link") {
                              existing.push(' ');
                              existing.push_str("internal-evernote-link");
                          }
                      })
                      .or_insert("internal-evernote-link".to_string());
                  
                  break;
              }
          }
      }
  }

  pub fn dom_to_content_div(&self) -> String {
    let mut content = String::new();

    for child in &self.root.children {
        match child {
            XMLNode::Element(elem) => {
                content.push_str(&element_to_string(elem));
            }
            XMLNode::Text(text) => {
                content.push_str(text);
            }
            _ => {
                // Optionally handle Comments, CDATA, etc.
            }
        }
    }

    content
  }
}


impl EvernoteToProcess {
  pub fn new(evernote_note: &Note) -> Self {
    // Handle GUID parsing with proper error handling
    let guid_str = evernote_note.guid.as_ref()
        .and_then(|g| if g.is_empty() { None } else { Some(g.as_str()) })
        .unwrap_or_else(|| {
            eprintln!("Warning: Empty or missing GUID in Evernote note, generating new UUID");
            ""
        });
    
    let guid: Uuid = if guid_str.is_empty() {
        Uuid::new_v4() // Generate a new UUID if the original is empty/invalid
    } else {
        Uuid::from_str(guid_str).unwrap_or_else(|e| {
            eprintln!("Warning: Failed to parse GUID '{}': {:?}, generating new UUID", guid_str, e);
            Uuid::new_v4()
        })
    };
    
    // Handle notebook GUID - use the same logic as note GUID
    let notebook_guid_str = evernote_note.notebook_guid.as_ref()
        .and_then(|g| if g.is_empty() { None } else { Some(g.as_str()) })
        .unwrap_or_else(|| {
            eprintln!("Warning: Empty or missing notebook GUID in Evernote note, using note GUID");
            guid_str
        });
    
    let notebook_guid: Uuid = if notebook_guid_str.is_empty() {
        guid // Use the note GUID if notebook GUID is empty
    } else {
        Uuid::from_str(notebook_guid_str).unwrap_or_else(|e| {
            eprintln!("Warning: Failed to parse notebook GUID '{}': {:?}, using note GUID", notebook_guid_str, e);
            guid
        })
    };
    
    let title = evernote_note.title.clone().unwrap_or_else(|| "Untitled Note".to_string());
    let content = evernote_note.content.clone().unwrap_or_else(|| "".to_string());
    let created = evernote_note.created.unwrap_or(0);
    let updated = evernote_note.updated.unwrap_or(0);

    let mut resources_collector: HashMap<String, NotearamaNoteResource> = HashMap::new();
    if let Some(resources) = &evernote_note.resources {
      for resource in resources {
        if let Some(res_data) = &resource.data {
          let data = NotearamaNoteResourceData::new(res_data);

          let mime = resource.mime.clone().unwrap_or_else(|| "application/octet-stream".to_string());
          let width = resource.width;
          let height = resource.height;
          let duration = resource.duration;

          let mut original_file_name = "download_me.unknown".to_string();
          if let Some(attrs) = &resource.attributes {
            if let Some(fname) = &attrs.file_name {
                original_file_name = fname.clone();
            }
          }

          resources_collector.insert(data.body_hash.content_hash.clone(), NotearamaNoteResource {
            data,
            mime,
            width,
            height,
            duration,
            original_file_name,
          });
        }
      }
    }

    EvernoteToProcess {
      guid,
      title,
      content,
      created,
      updated,
      notebook_guid,
      resources: Some(resources_collector),
    }
  }
}


impl NotearamaNoteResourceData {
  pub fn new(data: &Data) -> Self {
    //let body_hash = hex::encode(&data.body_hash.clone().unwrap());
    let mut body_hash = NotearamaNoteResourceBodyHash { content_hash: "".to_string(), file_name: "".to_string() };
    if let Some(body) = &data.body {
      body_hash = NotearamaNoteResourceBodyHash::new(body);
    }

    let size = data.size.unwrap_or(0);
    let body = data.body.clone().unwrap_or_else(|| Vec::new());

    NotearamaNoteResourceData {
      body_hash,
      size,
      body,
    }
  }
}


impl NotearamaNoteResourceBodyHash {
  pub fn new(bytes: &[u8]) -> Self {
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let hash = hasher.finalize();

    let md5_digest = md5::compute(&bytes);
    let content_hash = hex::encode(*md5_digest);
    let file_name = hex::encode(hash);

    NotearamaNoteResourceBodyHash {
      content_hash,
      file_name,
    }
  }
}


impl NotearamaNoteCssDocument {
    pub fn new() -> Self {
        Self {
            content: Vec::<String>::new(),
            document: "".to_string(),
        }
    }

    pub fn open_class(&mut self, class_name: &str) {
        self.content.push(format!(".{} {{\n", class_name));
    }

    pub fn insert_style_into_class(&mut self, style_line: &str) {
        self.content.push(format!("\t{};\n", style_line));
    }

    pub fn close_class(&mut self) {
        self.content.push("}\n\n".to_string());
    }

    // pub fn output_css_file(&mut self) -> String {
    //     self.content.iter().map(|s| s.as_str()).collect()
    // }

    pub fn finalize_document(&mut self) {
        self.document = self.content.join("");
    }

    pub fn generate_remote_filename(&self) -> Option<String> {
        if self.document.len() > 0 {
            Some(format!("/note-content/{}.css", hash_data(self.document.as_bytes())))
        } else {
            None
        }
    }

    pub fn generate_filename_sha256_hash(&self) -> Option<String> {
        if self.document.len() > 0 {
            Some(format!("{}.css", hash_data(self.document.as_bytes())))
        } else {
            None
        }
    }

    pub fn generate_integrity_sha256_hash(&self) -> Option<String> {
        if self.document.len() > 0 {
            Some(generate_integrity_hash(self.document.as_bytes()))
        } else {
            None
        }
    }

}












///////////////////////////////////////////////////////////////////////////////////////////////////



// FUNCTIONS //////////////////////////////////////////////////////////////////////////////////////


fn element_from_string(xml: &str) -> XmlElement {
    XmlElement::parse(&mut Cursor::new(xml)).expect("Invalid XML fragment")
}

// --en-naturalWidth:300; --en-naturalHeight:388;
fn generate_style_string_for_img(input: &str) -> String {
    let mut replaced: String = input.replace("--en-naturalWidth", "width");
    replaced = replaced.replace("--en-naturalHeight", "height");

  replaced
}

async fn process_data_url(data: &str, s3: &S3Client) -> Result<String, NotearamaWebError> {
  let (html_mime, base64_data) = extract_base64_and_mime(data).unwrap();
  let mime = strip_mime_suffix(&html_mime);
  let file_extension = derive_file_extension(mime);

  let data_as_bytes = decode_base64_data(&base64_data);
  let filename_hash = hash_data(&data_as_bytes);

  let clamav = ClamavSocket::new().await.unwrap();
  let scan_result = clamav.scan_file_data(&data_as_bytes).await?;

  let mut remote_filename: String = "".to_string();
  if scan_result {
    println!("CLEAN!");

    let new_filename = format!("{}.{}", filename_hash, file_extension);
    remote_filename = format!("/note-content/{}", &new_filename);
    

    let s3_byte_stream = ByteStream::from(data_as_bytes.clone());
    let _ = s3.client
        .put_object()
        .bucket(&(*AWS_S3_BUCKET))
        .key(&new_filename)
        .body(s3_byte_stream)
        .send()
        .await;
  }

  Ok(remote_filename)
}

fn extract_base64_and_mime(data: &str) -> Option<(String, String)> {
    let (meta, base64_data) = data.strip_prefix("data:")?.split_once(',')?;
    let mime = meta.split_once(';')?.0.to_string();
    Some((mime, base64_data.to_string()))
}


fn derive_file_extension(mime: &str) -> &str {
    if let Ok(mime_type) = mime.parse::<Mime>() {
        if let Some(exts) = get_mime_extensions(&mime_type) {
            return exts[0];
        } else {
            if let Some(ext) = mime.split("/").nth(1) {
                return ext;
            } else {
                return "bin";
            }
        }
    } else {
        return "bin";
    }
}


fn find_first_data_url(input: &str) -> Option<&str> {
    let re = Regex::new(r#"data:[^;]+;base64,[A-Za-z0-9+/=]+"#).unwrap();
    re.find(input).map(|m| m.as_str())
}

fn strip_mime_suffix(mime: &str) -> &str {
    mime.split('+').next().unwrap_or(mime)
}


fn decode_base64_data(data: &str) -> Vec<u8> {
    STANDARD.decode(data).unwrap()
}


fn hash_data(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let hash = hasher.finalize();

    let filename = hex::encode(hash);
    filename
}

fn generate_integrity_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let hash = hasher.finalize(); // This is a [u8; 32]

    let b64 = STANDARD.encode(hash);

    format!("sha256-{}", b64)
}


fn replace_data_uri(input: &str, new_url: &str) -> String {
    // Matches either:
    // - raw: data:<...>
    // - wrapped: url("data:<...>") or url('data:<...>') or url(data:<...>)
    let re = Regex::new(r#"url\((?:["']?)data:[^)]+?\)|\bdata:[^"'\s)><;]+"#).unwrap();
    re.replace(input, format!(r#"url("{}")"#, new_url)).to_string()
}


fn extract_note_guid(href: &str) -> Option<String> {
    href.split('/')
        .filter(|s| !s.is_empty())
        .nth(4) // Note GUID is 5th non-empty part
        .map(|s| s.to_string())
}


fn extract_notebook_guid(href: &str) -> Option<String> {
    href.split('/')
        .filter(|s| !s.is_empty())
        .nth(5) // Notebook GUID is 6th non-empty part
        .map(|s| s.to_string())
}


pub fn element_to_string(elem: &XmlElement) -> String {
    let mut buf = Cursor::new(Vec::new());
    let config = EmitterConfig::new()
        .perform_indent(false)
        .write_document_declaration(false);  // ← disables <?xml ... ?>
    elem.write_with_config(&mut buf, config).unwrap();
    String::from_utf8(buf.into_inner()).unwrap()
}


pub fn remove_invalid_self_closing_tags(input: &str) -> String {
    let pattern = Regex::new(r"(?i)<(b|i|u|em|strong)\s*/>").unwrap();
    pattern.replace_all(input, "").to_string()
}


pub fn sanitize_html_fragment(input: &str) -> String {
    let document = parse_html().from_utf8().read_from(&mut Cursor::new(input)).unwrap();

    // Remove <script> tags
    for script in document.select("script").unwrap() {
        script.as_node().detach();
    }

    // Select <body>
    let body = document
        .select_first("body")
        .expect("No <body> tag found");

    let body_node = body.as_node();

    // Serialize each child of <body>
    let mut output = Vec::new();
    for child in body_node.children() {
        serialize(&mut output, &child, SerializeOpts::default()).unwrap();
    }

    String::from_utf8(output).unwrap()
}


///////////////////////////////////////////////////////////////////////////////////////////////////