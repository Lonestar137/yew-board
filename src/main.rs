use yew::prelude::*;

// Card component with props for index, count, and callback to increment
#[derive(Properties, PartialEq)]
struct CardProps {
    index: usize,
    count: usize,
    on_increment: Callback<usize>,
}

#[function_component(XYZ)]
fn xyz() -> Html {
    let cb = Callback::from(move |message: String| web_sys::console::log_1(&message.into()));

    html!(
        <div>
            <h1>{"Hello"}</h1>
            <button onclick={move|_|{cb.emit(String::from("hello world"))}}>{"click"}</button>
        </div>
    )
}

#[function_component(Card)]
fn card(props: &CardProps) -> Html {
    let on_click = {
        let on_increment = props.on_increment.clone();
        let index = props.index;
        Callback::from(move |_: MouseEvent| on_increment.emit(index))
    };

    html! {
        <div class="block p-6 max-w-sm bg-white rounded-lg border border-gray-200 shadow-md m-2">
            <h2 class="mb-2 text-2xl font-bold text-gray-900">{ format!("Card {}", props.index + 1) }</h2>
            <p class="font-normal text-gray-700">
                { format!("Current count: {}", props.count) }
            </p>
            <button onclick={on_click} class="mt-4 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600">
                { "Increment" }
            </button>
        </div>
    }
}

#[function_component(App)]
fn app() -> Html {
    let n = 25; // number of cards
    let counts = use_state(|| vec![0; n]);

    let on_increment = {
        let counts = counts.clone();
        Callback::from(move |index: usize| {
            let mut new_counts = (*counts).clone();
            if let Some(count) = new_counts.get_mut(index) {
                *count += 1;
            }
            counts.set(new_counts);
        })
    };

    html! {
        <div class="mx-0 md:mx-[10%]">
            {" TEST "}
            <hr class="border-t-2 border-gray-400 my-4" />
            {" TEST "}
            <div class="flex flex-wrap gap-4">
                {for (0..n).map(|i| html! {
                    <div>
                        <Card index={i} count={counts[i]} on_increment={on_increment.clone()} />
                        <XYZ />
                    </div>
                })}
            </div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
