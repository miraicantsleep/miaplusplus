//! What lecturers posted for each course.
use super::super::{AuthResult, Connection, Context, fresh, selector};
use super::{
    PAGE_TTL, SESSION_EXPIRED,
    courses::UPDATES,
    requests::{PAGE_CONCURRENCY, ajax_result},
    text::{id_text, plain_text},
};
use futures_util::{StreamExt, stream};
use scraper::Html;
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc, time::Instant};
use tauri::Url;

/// When each module's settings were last saved, from a
/// `core_course_get_updates_since` reply asked for "configuration".
fn module_times(data: &Value) -> HashMap<u64, u64> {
    data.pointer("/instances")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("contextlevel").and_then(Value::as_str) == Some("module"))
        .filter_map(|item| {
            let time = item
                .get("updates")?
                .as_array()?
                .iter()
                .find(|update| update.get("name").and_then(Value::as_str) == Some("configuration"))?
                .get("timeupdated")?
                .as_u64()?;
            Some((item.get("id")?.as_u64()?, time))
        })
        .collect()
}

/// What lecturers posted for each in-progress course, in course order.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomMaterials {
    courses: Vec<CourseMaterials>,
    /// Every course answered; otherwise some are missing.
    complete: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CourseMaterials {
    /// Moodle's course start; edits before it are last semester's.
    #[serde(skip)]
    start: u64,
    id: u64,
    /// Classroom gave this course's change times, so a material without
    /// one was last saved before the course started.
    dated: bool,
    name: String,
    url: String,
    sections: Vec<MaterialSection>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct MaterialSection {
    title: String,
    url: Option<String>,
    materials: Vec<Material>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Material {
    id: u64,
    name: String,
    kind: MaterialKind,
    url: String,
    /// The file's type as Classroom's icon names it ("pdf", "powerpoint"),
    /// for files only, when the course page shows it.
    file_type: Option<String>,
    /// When the lecturer last saved it, as a Unix time, if that was after
    /// the course started.
    updated_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum MaterialKind {
    File,
    Folder,
    Link,
    Page,
    Book,
}

impl MaterialKind {
    fn from_module(module: &str) -> Option<Self> {
        Some(match module {
            "resource" => Self::File,
            "folder" => Self::Folder,
            "url" => Self::Link,
            "page" => Self::Page,
            "book" => Self::Book,
            _ => return None,
        })
    }
}

impl Connection {
    /// Course names and parsed pages, from memory when fresh.
    async fn course_pages(
        &self,
        courses: &[(u64, String)],
        context: &Context,
    ) -> AuthResult<Vec<(u64, String, Arc<CoursePage>)>> {
        let mut results = stream::iter(courses.iter().cloned())
            .map(|(id, name)| async move {
                let page = self.course_page(id, context).await;
                (id, name, page)
            })
            .buffer_unordered(PAGE_CONCURRENCY);
        let mut pages = Vec::new();
        while let Some((id, name, page)) = results.next().await {
            match page {
                Ok(page) => pages.push((id, name, page)),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                // One course failing should not hide the others.
                Err(_) => {}
            }
        }
        Ok(pages)
    }

    async fn course_page(&self, id: u64, context: &Context) -> AuthResult<Arc<CoursePage>> {
        if let Some((at, page)) = self.memo.lock().unwrap().pages.get(&id)
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(Arc::clone(page));
        }
        let lock = {
            let mut inflight = self.inflight_pages.lock().unwrap();
            Arc::clone(inflight.entry(id).or_default())
        };
        let _guard = context.race(lock.lock()).await?;
        if let Some((at, page)) = self.memo.lock().unwrap().pages.get(&id)
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(Arc::clone(page));
        }
        let body = self
            .classroom_page(&format!("/course/view.php?id={id}"), context)
            .await?;
        let page = Arc::new(CoursePage::parse(&body));
        self.memo
            .lock()
            .unwrap()
            .pages
            .insert(id, (Instant::now(), Arc::clone(&page)));
        Ok(page)
    }

    /// The materials of every in-progress course, from one batched call for
    /// their format state. Course pages are read only for courses with
    /// files, to learn each file's type; they are usually in memory already.
    pub(in crate::auth) async fn classroom_materials(
        &self,
        context: &Context,
    ) -> AuthResult<ClassroomMaterials> {
        if let Some((at, materials)) = &self.memo.lock().unwrap().materials
            && fresh(*at, Instant::now(), PAGE_TTL)
        {
            return Ok(materials.clone());
        }
        let courses = self.classroom_course_list(context).await?;
        if courses.is_empty() {
            return Ok(ClassroomMaterials {
                courses: Vec::new(),
                complete: true,
            });
        }
        let key = self.classroom_key.as_deref().ok_or(SESSION_EXPIRED)?;
        // The format state (shared with the other stages) and when each
        // activity last changed, asked at the same time.
        let ids: Vec<u64> = courses.iter().map(|course| course.id).collect();
        let update_args = courses
            .iter()
            .map(|course| {
                json!({
                    "courseid": course.id,
                    "since": course.start.unwrap_or(0),
                    "filter": ["configuration"],
                })
            })
            .collect();
        let (states, updates) = tokio::join!(
            self.course_states(&ids, context),
            self.classroom_ajax_calls(key, UPDATES, update_args, context),
        );
        let states = states?;
        let update_replies: Vec<Value> = match updates {
            Ok(Value::Array(replies)) => replies,
            Err(error) if error == SESSION_EXPIRED => return Err(error),
            // Without it the list still shows, undated, and is not kept.
            _ => Vec::new(),
        };

        let complete = states.len() == courses.len();
        let mut found = Vec::new();
        let mut found_indices = Vec::new();
        for (course_idx, course) in courses.iter().enumerate() {
            let Some(state) = states.get(&course.id) else {
                continue;
            };
            found_indices.push(course_idx);
            found.push(CourseMaterials {
                start: course.start.unwrap_or(0),
                dated: false,
                id: course.id,
                name: course.name.clone(),
                url: course.url.clone(),
                sections: course_materials(state, &self.origin),
            });
        }

        // Apply last-changed timestamps.
        let mut dated = true;
        for (course_idx, course) in found_indices.into_iter().zip(found.iter_mut()) {
            if course.sections.is_empty() {
                continue;
            }
            let Some(reply) = update_replies.get(course_idx).cloned() else {
                dated = false;
                continue;
            };
            let times = match ajax_result(reply) {
                Ok(data) => module_times(&data),
                Err(error) if error == SESSION_EXPIRED => return Err(error),
                Err(_) => {
                    dated = false;
                    continue;
                }
            };
            course.dated = true;
            for material in course
                .sections
                .iter_mut()
                .flat_map(|section| &mut section.materials)
            {
                material.updated_at = times.get(&material.id).copied();
            }
        }

        let with_files: Vec<(u64, String)> = found
            .iter()
            .filter(|course| {
                course
                    .sections
                    .iter()
                    .flat_map(|section| &section.materials)
                    .any(|material| material.kind == MaterialKind::File)
            })
            .map(|course| (course.id, course.name.clone()))
            .collect();
        let pages: HashMap<u64, Arc<CoursePage>> = self
            .course_pages(&with_files, context)
            .await?
            .into_iter()
            .map(|(id, _, page)| (id, page))
            .collect();
        for course in &mut found {
            let Some(page) = pages.get(&course.id) else {
                continue;
            };
            for material in course
                .sections
                .iter_mut()
                .flat_map(|section| &mut section.materials)
            {
                if material.kind == MaterialKind::File {
                    material.file_type = page.files.get(&material.id).cloned();
                }
            }
        }

        let materials = ClassroomMaterials {
            courses: found,
            complete,
        };
        if complete && dated {
            self.memo.lock().unwrap().materials = Some((Instant::now(), materials.clone()));
        }
        Ok(materials)
    }
}

/// What only a rendered course page says: each file's type.
pub(in crate::auth::apps) struct CoursePage {
    /// File types by module id, from each file's icon.
    files: HashMap<u64, String>,
}

impl CoursePage {
    fn parse(body: &str) -> Self {
        Self {
            files: file_types(&Html::parse_document(body)),
        }
    }
}

/// Classroom draws each file with an icon named for its type, such as
/// `…/f/pdf`, which is the only place a course page says what a file is.
fn file_types(html: &Html) -> HashMap<u64, String> {
    let mut types = HashMap::new();
    for activity in html.select(selector("li.activity.modtype_resource[data-id]")) {
        let Some(id) = activity
            .value()
            .attr("data-id")
            .and_then(|id| id.parse().ok())
        else {
            continue;
        };
        let kind = activity
            .select(selector("img.activityicon"))
            .filter_map(|icon| icon.value().attr("src"))
            .find_map(|src| {
                let kind = src.split("/f/").nth(1)?.split(['?', '/']).next()?;
                (!kind.is_empty()
                    && kind.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    }))
                .then(|| kind.to_owned())
            });
        if let Some(kind) = kind {
            types.insert(id, kind);
        }
    }
    types
}

/// One course's sections and materials from its format state, skipping
/// what the student cannot open and sections with nothing to read.
fn course_materials(state: &Value, origin: &Url) -> Vec<MaterialSection> {
    let on_classroom = |url: &str| {
        Url::parse(url)
            .ok()
            .filter(|url| url.origin() == origin.origin())
            .map(|url| url.to_string())
    };
    let modules: HashMap<String, &Value> = state
        .get("cm")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|module| Some((id_text(module.get("id")?)?, module)))
        .collect();
    state
        .get("section")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|section| section.get("visible").and_then(Value::as_bool) != Some(false))
        .filter_map(|section| {
            let materials: Vec<Material> = section
                .get("cmlist")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|id| modules.get(&id_text(id)?))
                .filter_map(|module| {
                    if module.get("uservisible").and_then(Value::as_bool) != Some(true) {
                        return None;
                    }
                    let kind = MaterialKind::from_module(module.get("module")?.as_str()?)?;
                    let name = plain_text(module.get("name")?.as_str()?);
                    Some(Material {
                        id: id_text(module.get("id")?)?.parse().ok()?,
                        name: (!name.is_empty()).then_some(name)?,
                        kind,
                        url: on_classroom(module.get("url")?.as_str()?)?,
                        file_type: None,
                        updated_at: None,
                    })
                })
                .collect();
            if materials.is_empty() {
                return None;
            }
            Some(MaterialSection {
                title: section
                    .get("title")
                    .and_then(Value::as_str)
                    .map(plain_text)
                    .unwrap_or_default(),
                url: section
                    .get("sectionurl")
                    .and_then(Value::as_str)
                    .and_then(on_classroom),
                materials,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::testing::{course_state, origin};
    use super::*;

    #[test]
    fn materials_keep_the_course_order_and_only_what_the_student_can_open() {
        let sections = course_materials(&course_state(), &origin());
        assert_eq!(sections.len(), 1);
        let section = &sections[0];
        assert_eq!(section.title, "Week 1 & 2");
        assert_eq!(
            section.url.as_deref(),
            Some("https://classroom.its.ac.id/course/section.php?id=2")
        );
        let listed: Vec<(&str, MaterialKind)> = section
            .materials
            .iter()
            .map(|material| (material.name.as_str(), material.kind))
            .collect();
        assert_eq!(
            listed,
            [
                ("Read me first", MaterialKind::Page),
                ("Slides", MaterialKind::File),
                ("Course folder", MaterialKind::Link),
            ]
        );
        assert_eq!(section.materials[1].id, 20);
    }

    #[test]
    fn file_types_come_from_each_files_icon() {
        let html = Html::parse_document(
            r#"<ul>
            <li class="activity resource modtype_resource" data-id="20">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/core/1/f/pdf?filtericon=1"></li>
            <li class="activity resource modtype_resource" data-id="21">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/resource/1/monologo"></li>
            <li class="activity url modtype_url" data-id="22">
              <img class="activityicon" src="https://classroom.its.ac.id/theme/image.php/remui/core/1/f/pdf"></li>
            </ul>"#,
        );
        assert_eq!(file_types(&html), HashMap::from([(20, "pdf".to_owned())]));
    }

    #[test]
    fn material_times_are_when_the_settings_were_saved() {
        // The shape Classroom returned for a course asked for "configuration".
        let data = json!({ "instances": [
            { "contextlevel": "module", "id": 357804,
              "updates": [{ "name": "configuration", "timeupdated": 1788335383 }] },
            { "contextlevel": "module", "id": 390796,
              "updates": [{ "name": "submissions", "itemids": [733238] },
                          { "name": "configuration", "timeupdated": 1790735971 }] },
            { "contextlevel": "module", "id": 5,
              "updates": [{ "name": "contentfiles", "itemids": [1] }] },
            { "contextlevel": "course", "id": 20050,
              "updates": [{ "name": "configuration", "timeupdated": 1 }] }
        ], "warnings": [] });
        assert_eq!(
            module_times(&data),
            HashMap::from([(357804, 1788335383), (390796, 1790735971)])
        );
    }
}
