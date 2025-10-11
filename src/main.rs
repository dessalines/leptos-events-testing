use leptos::{
    attr::Value,
    ev::{self, SubmitEvent},
    html::*,
    prelude::*,
};

#[derive(Clone, Debug)]
struct CommentForm {
    comment: String,
    likes: i32,
}

fn main() {
    leptos::mount::mount_to_body(App)
}

#[component]
fn App() -> impl IntoView {
    let comment_form_data = RwSignal::new(None);
    let show_test_form = RwSignal::new(false);

    div().child((
        h1().child("A sample form"),
        // The event pushed up is being used to set a signal directly,
        // although instead it would more likely do an API call, the results setting the signal.
        CommentForm(CommentFormProps {
            on_submit: move |e| comment_form_data.set(Some(e)),
        }),
        SubmittedCommentForm(SubmittedCommentFormProps {
            comment_form: comment_form_data.into(),
        }),
        button()
            .on(ev::click, move |_| {
                show_test_form.set(!show_test_form.get())
            })
            .class("btn my-4")
            .child("Click to show / hide test form"),
        Show(
            ShowProps::builder()
                .when(move || show_test_form.get())
                .children(ToChildren::to_children(|| TestSubmittedCommentForm()))
                .build(),
        ),
    ))
}

/// An example of a show if component. Always use Signal for props.
/// Its immutable, can take in either read signals, or static props with into
/// This makes testing and debugging much easier.
#[component]
fn SubmittedCommentForm(comment_form: Signal<Option<CommentForm>>) -> impl IntoView {
    move || {
        comment_form.get().map(|cf| {
            div().child((
                hr(),
                format!("Submitted Comment: {}, Likes: {}", cf.comment, cf.likes),
            ))
        })
    }
}

#[component]
fn TestSubmittedCommentForm() -> impl IntoView {
    let data = CommentForm {
        comment: "no u!".to_string(),
        likes: 89,
    };
    div().child(SubmittedCommentForm(SubmittedCommentFormProps {
        comment_form: Some(data).into(),
    }))
}

/// A sample comment form, which pushes up an on_submit event with the form data.
#[component]
fn CommentForm(on_submit: impl Fn(CommentForm) + 'static) -> impl IntoView {
    let comment = RwSignal::new("".to_string());

    // The browser seems to demand strings, no numbers.
    let likes = RwSignal::new("".to_string());

    let form_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        on_submit(CommentForm {
            comment: comment.get(),
            likes: likes.get().parse().expect("is number"),
        })
    };

    div().child(
        form()
            .class("flex flex-col gap-4")
            .on(ev::submit, form_submit)
            .child((
                input()
                    .bind(Value, comment)
                    .class("input")
                    .placeholder("a comment"),
                input()
                    .bind(Value, likes)
                    .attr("type", "number")
                    .class("input")
                    .placeholder("number of likes"),
                button()
                    .attr("type", "submit")
                    .class("btn btn-primary")
                    .child("Submit"),
            )),
    )
}
