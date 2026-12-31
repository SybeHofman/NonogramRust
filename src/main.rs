use iced::{
  Border,
  Color,
  Element,
  application,
  border::Radius,
  mouse,
  widget::{ column, container, mouse_area },
};

#[derive(Default, Clone, Copy)]
struct Position {
  x: usize,
  y: usize,
}

#[derive(Default, Clone, Copy)]
struct Square {
  is_on: bool,
  is_crossed: bool,
  is_puzzle_on: bool,
}

#[derive(Default, Clone)]
struct Board {
  size: (u128, u128),
  squares: Vec<Vec<Square>>,
}

impl Board {
  fn get(&self, position: Position) -> Option<&Square> {
    return self.squares.get(position.x).and_then(|row| { row.get(position.y) });
  }

  fn get_mut(&mut self, position: Position) -> Option<&mut Square> {
    return self.squares.get_mut(position.x).and_then(|row| { row.get_mut(position.y) });
  }
}

#[derive(Clone, Copy)]
enum Message {
  Toggle(Position),
  ToggleCrossed(Position),
}

fn update(board: &mut Board, message: Message) {
  match message {
    Message::Toggle(position) => {
      let Some(square) = board.get_mut(position) else {
        return;
      };

      if square.is_crossed {
        return;
      }

      square.is_on = !square.is_on;
    }

    Message::ToggleCrossed(position) => {
      let Some(square) = board.get_mut(position) else {
        return;
      };

      if square.is_on {
        return;
      }

      square.is_crossed = !square.is_crossed;
    }
  }
}

fn view(board: &Board) -> Element<'_, Message> {
  let elements = board.squares
    .iter()
    .enumerate()
    .flat_map(|(x, row)| {
      row
        .iter()
        .enumerate()
        .map(move |(y, square)| {
          let nono_box = container("")
            .width(100)
            .height(100)
            .style(|theme| {
              container
                ::bordered_box(theme)
                .background(Color::from_rgb(1.0, 1.0, 1.0))
                .border(Border {
                  color: Color::from_rgb(0.0, 0.0, 0.0),
                  width: 2.0,
                  radius: Radius {
                    top_left: 0.0,
                    top_right: 0.0,
                    bottom_left: 0.0,
                    bottom_right: 0.0,
                  },
                })
            });

          mouse_area(nono_box)
            .on_press(Message::Toggle(Position { x, y }))
            .on_right_press(Message::ToggleCrossed(Position { x, y }))
            // Optional: change cursor to a pointer hand on hover
            .interaction(mouse::Interaction::Pointer)
            .into()
        })
    });

  column(elements).into()
}

fn main() -> iced::Result {
  let board = Board {
    size: (2, 2),
    squares: vec![
      vec![Square::default(), Square::default()],
      vec![Square::default(), Square::default()]
    ],
  };

  //main application function
  application(move || board.clone(), update, view).run()
}
