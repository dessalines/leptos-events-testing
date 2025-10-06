use leptos::{ev::SubmitEvent, prelude::*};

#[derive(Clone, Debug)]
struct CommentFormData {
    comment: String,
    likes: i32,
}

fn main() {
    leptos::mount::mount_to_body(App)
}

#[component]
fn App() -> impl IntoView {
    let comment_form_data = RwSignal::new(None);

    view! {
        <div>
            <h1>a sample form</h1>
            <CommentForm on_submit=move |e| comment_form_data.set(Some(e)) />
            <SubmittedCommentForm comment_form=comment_form_data />
        </div>
    }
}

#[component]
fn SubmittedCommentForm(
    #[prop(into)] comment_form: Signal<Option<CommentFormData>>,
) -> impl IntoView {
    move || {
        comment_form.get().map(|cf| {
            view! { {format!("Submitted Comment: {}, Likes: {}", cf.comment, cf.likes)} }
        })
    }
}

#[component]
fn Test() -> impl IntoView {
    let sample_data = Some(CommentFormData {
        comment: "nope".to_string(),
        likes: 33,
    });
    view! { <SubmittedCommentForm comment_form=sample_data /> }
}

/// A sample comment form, which pushes up an on_submit event with the form data.
#[component]
fn CommentForm(on_submit: impl Fn(CommentFormData) + 'static) -> impl IntoView {
    let comment = RwSignal::new("".to_string());

    // The browser seems to demand strings, no numbers.
    let likes = RwSignal::new("".to_string());

    let form_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        on_submit(CommentFormData {
            comment: comment.get(),
            likes: likes.get().parse().expect("is number"),
        })
    };
    view! {
        <div>
            <form class="flex flex-col gap-4" on:submit=form_submit>
                <input class="input" placeholder="a comment" bind:value=comment />
                <input class="input" type="number" placeholder="number of likes" bind:value=likes />
                <button class="btn btn-primary" type="submit">
                    Submit
                </button>

            </form>
        </div>
    }
}
