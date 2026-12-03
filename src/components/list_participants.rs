use crate::components::{DidLabel, ParticipantContextStateLabel};
use crate::models::ParticipantItem;
use patternfly_yew::prelude::*;
use std::rc::Rc;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct ListParticipantsProps {
  pub participant_items: Vec<ParticipantItem>,
  pub offset: usize,
  pub limit: usize,
  pub onoffset: Callback<usize>,
  pub onlimit: Callback<usize>,
  pub ondelete: Callback<String>,
  pub onshow: Callback<String>,
}

#[component]
pub fn ListParticipants(props: &ListParticipantsProps) -> Html {
  let header = html_nested! {
    <TableHeader<Columns>>
      <TableColumn<Columns> label="Identifier" index={Columns::Identity} />
      <TableColumn<Columns> label="State" index={Columns::State} />
      <TableColumn<Columns> label="" index={Columns::Actions} />
    </TableHeader<Columns>>
  };

  let total_entries: Option<usize> = None;

  let nav_callback = use_callback(
    (
      props.offset,
      props.limit,
      total_entries,
      props.onoffset.clone(),
    ),
    |page: Navigation, (offset, limit, total_entries, onoffset)| {
      let offset = match page {
        Navigation::First => 0,
        Navigation::Last => (total_entries.unwrap_or_default().saturating_sub(1) / limit) * limit,
        Navigation::Previous => *offset - limit,
        Navigation::Next => *offset + limit,
        Navigation::Page(n) => n * limit,
      };
      onoffset.emit(offset);
    },
  );

  let rows = props
    .participant_items
    .iter()
    .map(|participant_item| ParticipantItemRenderer {
      participant_item: participant_item.clone(),
      ondelete: props.ondelete.clone(),
      onshow: props.onshow.clone(),
    })
    .collect();

  let (entries, _) = use_table_data(MemoizedTableModel::new(Rc::new(rows)));

  html!(
    <>
      <Toolbar>
        <ToolbarContent>
          <ToolbarItem r#type={ToolbarItemType::Pagination}>
            <Pagination
              offset={props.offset}
              entries_per_page_choices={vec![5, 10, 25, 50, 100]}
              selected_choice={props.limit}
              onlimit={&props.onlimit}
              onnavigation={&nav_callback}
            />
          </ToolbarItem>
        </ToolbarContent>
      </Toolbar>
      <Table<Columns, UseTableData<Columns, MemoizedTableModel<ParticipantItemRenderer>>>
        mode={TableMode::Compact}
        {header}
        {entries}
      />
    </>
  )
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Columns {
  Identity,
  State,
  Actions,
}

#[derive(Clone, Debug)]
struct ParticipantItemRenderer {
  participant_item: ParticipantItem,
  ondelete: Callback<String>,
  onshow: Callback<String>,
}

impl TableEntryRenderer<Columns> for ParticipantItemRenderer {
  fn render_cell(&self, context: CellContext<'_, Columns>) -> Cell {
    match context.column {
      Columns::Identity => html! { <DidLabel did={self.participant_item.identity.to_string()} /> },
      Columns::State => html! {
        <ParticipantContextStateLabel
          participant_context_state={self.participant_item.state.clone()}
        />
      },
      Columns::Actions => {
        let participant_id = self.participant_item.id.to_string();
        let ondelete = self.ondelete.clone();
        let onshow = self.onshow.clone();

        html!(
          <Split gutter=true>
            <SplitItem>
              <ShowParticipant participant_id={participant_id.clone()} {onshow} />
            </SplitItem>
            <SplitItem>
              <DeleteParticipant {participant_id} {ondelete} />
            </SplitItem>
          </Split>
        )
      }
    }
    .into()
  }
}

#[derive(Clone, PartialEq, Properties)]
pub struct DeleteParticipantProps {
  pub participant_id: String,
  pub ondelete: Callback<String>,
}

#[function_component]
pub fn DeleteParticipant(props: &DeleteParticipantProps) -> Html {
  let onclick = use_callback(
    (props.ondelete.clone(), props.participant_id.clone()),
    move |_, (ondelete, participant_id)| {
      ondelete.emit(participant_id.clone());
    },
  );

  html!(<Button variant={ButtonVariant::Danger} icon={Icon::Trash} {onclick}>{ "Delete" }</Button>)
}

#[derive(Clone, PartialEq, Properties)]
pub struct ShowParticipantProps {
  pub participant_id: String,
  pub onshow: Callback<String>,
}

#[function_component]
pub fn ShowParticipant(props: &ShowParticipantProps) -> Html {
  let onclick = use_callback(
    (props.onshow.clone(), props.participant_id.clone()),
    move |_, (onshow, participant_id)| {
      onshow.emit(participant_id.clone());
    },
  );

  html!(<Button variant={ButtonVariant::Primary} icon={Icon::Eye} {onclick}>{ "Show" }</Button>)
}
