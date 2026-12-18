use minifb::{Window, WindowOptions, Key, KeyRepeat};

const WIDTH: usize = 800;
const HEIGHT: usize = 800;

fn main()
{
	let buffer = vec![0u32; WIDTH * HEIGHT];

	let mut window = Window::new(
		"MiniFB Test",
		WIDTH,
		HEIGHT,
		WindowOptions::default()
	).unwrap();

	window.set_target_fps(60);

	while window.is_open() && !window.is_key_down(Key::Escape)
	{
		window.update_with_buffer(
			&buffer,
			WIDTH,
			HEIGHT
		).unwrap();
	}
}