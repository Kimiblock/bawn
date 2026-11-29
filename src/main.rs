use std::process::ExitCode;
mod types;
mod validate_busname;
mod generator;
mod start;

fn main() -> ExitCode {
	let args = std::env::args();
	let args_len = args.len();
	if args_len <= 1 {
		help();
		return std::process::ExitCode::from(1);
	}
	let options = cmdline_dispatcher(args);

	let mut config = types::Config::new(
		&options.sandbox_name.unwrap(),
	);
	config.system.device_allow = vec![];
	if options.kvm {
		config.system.device_allow.push("kvm".to_string());
	}
	if options.game_mode {
		config.system.device_allow.push("dgpu".to_string());
		config.system.uclamp_max = 100;
	}
	if options.camera {
		config.system.device_allow.push(
			"camera".to_string()
		);
	};
	if options.x11 {
		config.privacy.x11_compat = true;
	}
	if ! options.lockdown {
		config.privacy.lockdown = false;
	}

	match options.action {
		types::Action::Start => {
			let result = start::start_portable(&config);
			match result {
				Ok(_string) => {},
				Err(e) => {
					println!(
						"{}",
						e.to_string(),
					);
					return ExitCode::FAILURE
				}
			};
		}

		types::Action::Inspect => {
			config.print();
		}
	};

	ExitCode::SUCCESS
}

fn cmdline_dispatcher(args: std::env::Args) -> types::CmdOptions {
	println!("Bawn started with {} arguments", args.len());
	let mut ret = types::CmdOptions {
		sandbox_name:	None,
		exec_name:	None,
		action:		types::Action::Start,
		game_mode:	false,
		x11:		false,
		lockdown:	true,
		kvm:		false,
		camera:		false,
	};

	for (idx, argument) in args.enumerate() {
		match idx {
			0 => {ret.exec_name = Some(argument);}
			1 => {
				ret.sandbox_name = Some(argument);
			}
			_ => {
				match argument.as_str() {
					"--inspect" => {
						ret.action = types::Action::Inspect;
					}
					"-x" | "--x11" => {
						ret.x11 = true
					}
					"-n" | "--no-lockdown" => {
						ret.lockdown = false
					}
					"-g" | "--game-mode" | "--discrete-gpu" => {
						ret.game_mode = true;
					}
					"-k" | "--kvm" => {
						ret.kvm = true;
					}
					"-c" | "--camera" => {
						ret.camera = true;
					}
					_ => {
						println!(
							"Unrecognised option {}",
							argument,
						);
					}
				}
			}
		};
	};
	let valid = ret.is_valid();
	if ! valid {
		panic!("Could not start sandbox: Invalid sandbox name")
	}
	return ret
}

fn help() {
	println!("This is bawn, a transient profile generator for the Portable sandbox");
	println!("Usage:");
	println!("	bawn <sandbox name> [options]");
	println!("	Note that <option> means required, [option] means optional");
	println!("	Available options:");
	println!("		--inspect: print out generated sandbox configuration");
	println!("		--discrete-gpu / -g: expose all GPUs to the sandbox");
	println!("		--x11 / -x: Enable access to X11 on Wayland");
	println!("		--no-lockdown / -n: Disable lockdown mode");
	println!("		-k / --kvm: Enable access to kernel virtual machine");
	println!("		-c / --camera: Enable access to the camera");
	println!("	All arguments must be valid UTF-8 characters, additional restrictions");
	println!("		apply for sandbox name");
}
