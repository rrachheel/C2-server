use reqwest::blocking::Client;

use serde::{Deserialize, Serialize};

use std::{
    env,
    process::Command,
    thread,
    time::{Duration, Instant},
};


// ============================================================
// SERVER → CLIENT
// ============================================================

#[derive(Deserialize)]
struct Task {

    kind: String,

    message: String,

}


// ============================================================
// CLIENT → SERVER
// ============================================================

#[derive(Serialize)]
struct Heartbeat<'a> {

    client_id: &'a str,

}


#[derive(Serialize)]
struct TaskResult<'a> {

    client_id: &'a str,

    result: &'a str,

}


#[derive(Serialize)]
struct HistoryResult<'a> {

    client_id: &'a str,

    command: &'a str,

    result: &'a str,

}


// ============================================================
// SAFE COMMAND PROCESSOR
// ============================================================

fn process_command(
    command: &str
) -> String {

    let command =
        command.trim();


    match command {

        // ----------------------------------------------------
        // HOSTNAME
        // ----------------------------------------------------

        "hostname" => {

            run_program(
                "hostname",
                &[]
            )

        }


        // ----------------------------------------------------
        // WHOAMI
        // ----------------------------------------------------

        "whoami" => {

            run_program(
                "whoami",
                &[]
            )

        }


        // ----------------------------------------------------
        // IPCONFIG
        // ----------------------------------------------------

        "ipconfig" => {

            run_program(
                "ipconfig",
                &[]
            )

        }


        // ----------------------------------------------------
        // SYSTEMINFO
        // ----------------------------------------------------

        "systeminfo" => {

            run_program(
                "systeminfo",
                &[]
            )

        }


        // ----------------------------------------------------
        // GET TIME
        // ----------------------------------------------------

        "get_time" => {

            run_program(
                "cmd",
                &[
                    "/C",
                    "echo %DATE% %TIME%"
                ]
            )

        }


        // ----------------------------------------------------
        // DISK INFO
        // ----------------------------------------------------

        "disk_info" => {

            run_program(
                "cmd",
                &[
                    "/C",
                    "wmic logicaldisk get name,freespace,size"
                ]
            )

        }


        // ----------------------------------------------------
        // SAFE ECHO
        // ----------------------------------------------------

        command
            if command.starts_with("echo ") =>
        {

            let text =
                command
                    .strip_prefix("echo ")
                    .unwrap_or("");


            if text.len() > 256 {

                return
                    "Echo text too long."
                    .to_string();

            }


            format!(
                "ECHO RESULT: {}",
                text
            )

        }


        // ----------------------------------------------------
        // REJECT EVERYTHING ELSE
        // ----------------------------------------------------

        _ => {

            "Command rejected: not in allowlist."
                .to_string()

        }

    }
}


// ============================================================
// RUN APPROVED PROGRAM
// ============================================================

fn run_program(
    program: &str,
    args: &[&str],
) -> String {

    match Command::new(program)
        .args(args)
        .output()
    {

        Ok(output) => {

            let stdout =
                String::from_utf8_lossy(
                    &output.stdout
                )
                .to_string();


            let stderr =
                String::from_utf8_lossy(
                    &output.stderr
                )
                .to_string();


            if !stdout.trim().is_empty() {

                stdout

            }

            else if !stderr.trim().is_empty() {

                stderr

            }

            else {

                "Command completed with no output."
                    .to_string()

            }

        }


        Err(error) => {

            format!(
                "Command error: {}",
                error
            )

        }

    }
}


// ============================================================
// PROCESS TASK
// ============================================================

fn process_task(
    task: Task
) -> String {

    match task.kind.as_str() {

        "PING" => {

            "PONG - Client is responding"
                .to_string()

        }


        "ECHO" => {

            format!(
                "ECHO RESULT: {}",
                task.message
            )

        }


        "HEARTBEAT" => {

            "HEARTBEAT OK - Client active"
                .to_string()

        }


        "COMMAND" => {

            process_command(
                &task.message
            )

        }


        _ => {

            "Unsupported task"
                .to_string()

        }

    }
}


// ============================================================
// MAIN
// ============================================================

fn main() {

    let args:
        Vec<String> =
            env::args().collect();


    // --------------------------------------------------------
    // ARGUMENT CHECK
    // --------------------------------------------------------

    if args.len() != 3 {

        println!(
            "Usage: client.exe <server_url> <client_id>"
        );

        return;

    }


    let server =
        args[1].trim_end_matches('/');


    let client_id =
        &args[2];


    if client_id.is_empty()
        || client_id.len() > 64
    {

        eprintln!(
            "Invalid client ID"
        );

        return;

    }


    // --------------------------------------------------------
    // HTTP CLIENT
    // --------------------------------------------------------

    let http =
        Client::builder()

            .timeout(
                Duration::from_secs(10)
            )

            .build()

            .expect(
                "Could not create HTTP client"
            );


    println!(
        "================================"
    );

    println!(
        "Rust VMware Lab Client Started"
    );

    println!(
        "================================"
    );

    println!(
        "Client ID: {}",
        client_id
    );

    println!(
        "Server: {}",
        server
    );


    // ========================================================
    // HEARTBEAT TIMER
    // ========================================================

    let mut last_heartbeat =
        Instant::now()
            - Duration::from_secs(300);


    // ========================================================
    // MAIN LOOP
    // ========================================================

    loop {

        // ====================================================
        // HEARTBEAT EVERY 5 MINUTES
        // ====================================================

        if last_heartbeat.elapsed()
            >= Duration::from_secs(300)
        {

            let heartbeat_url =
                format!(
                    "{}/api/heartbeat",
                    server
                );


            match http

                .post(
                    &heartbeat_url
                )

                .json(
                    &Heartbeat {
                        client_id
                    }
                )

                .send()
            {

                Ok(response)
                    if response.status().is_success()
                => {

                    println!(
                        "Heartbeat sent"
                    );


                    last_heartbeat =
                        Instant::now();

                }


                Ok(response) => {

                    println!(
                        "Heartbeat rejected: {}",
                        response.status()
                    );

                }


                Err(error) => {

                    println!(
                        "Heartbeat failed: {}",
                        error
                    );

                }

            }

        }


        // ====================================================
        // ASK SERVER FOR NEXT TASK
        // ====================================================

        let task_url =
            format!(
                "{}/api/task/{}",
                server,
                client_id
            );


        match http
            .get(&task_url)
            .send()
        {

            // ------------------------------------------------
            // SERVER RETURNED A VALID RESPONSE
            // ------------------------------------------------

            Ok(response)
                if response.status().is_success()
            => {

                match response
                    .json::<Option<Task>>()
                {

                    // ========================================
                    // TASK RECEIVED
                    // ========================================

                    Ok(Some(task)) => {

                        println!(
                            "Received task: {}",
                            task.kind
                        );


                        // Save command text before
                        // consuming task.

                        let command =
                            if task.kind == "COMMAND" {

                                Some(
                                    task.message.clone()
                                )

                            }

                            else {

                                None

                            };


                        // Execute approved task.

                        let result =
                            process_task(task);


                        println!(
                            "Result: {}",
                            result
                        );


                        // ====================================
                        // SEND RESULT
                        // ====================================

                        let result_url =
                            format!(
                                "{}/api/result",
                                server
                            );


                        match http

                            .post(
                                &result_url
                            )

                            .json(
                                &TaskResult {

                                    client_id,

                                    result:
                                        &result,

                                }
                            )

                            .send()
                        {

                            Ok(response) => {

                                println!(
                                    "Result status: {}",
                                    response.status()
                                );

                            }


                            Err(error) => {

                                println!(
                                    "Result error: {}",
                                    error
                                );

                            }

                        }


                        // ====================================
                        // SAVE COMMAND HISTORY
                        // ====================================

                        if let Some(command) =
                            command
                        {

                            let history_url =
                                format!(
                                    "{}/api/history",
                                    server
                                );


                            match http

                                .post(
                                    &history_url
                                )

                                .json(
                                    &HistoryResult {

                                        client_id,

                                        command:
                                            &command,

                                        result:
                                            &result,

                                    }
                                )

                                .send()
                            {

                                Ok(response) => {

                                    println!(
                                        "History status: {}",
                                        response.status()
                                    );

                                }


                                Err(error) => {

                                    println!(
                                        "History error: {}",
                                        error
                                    );

                                }

                            }

                        }

                    }


                    // ========================================
                    // NO TASK
                    // ========================================

                    Ok(None) => {

                        // Nothing to do.

                    }


                    // ========================================
                    // INVALID RESPONSE
                    // ========================================

                    Err(error) => {

                        println!(
                            "Invalid task response: {}",
                            error
                        );

                    }

                }

            }


            // ------------------------------------------------
            // SERVER RETURNED ERROR
            // ------------------------------------------------

            Ok(response) => {

                println!(
                    "Task request status: {}",
                    response.status()
                );

            }


            // ------------------------------------------------
            // CONNECTION ERROR
            // ------------------------------------------------

            Err(error) => {

                println!(
                    "Task request failed: {}",
                    error
                );

            }

        }


        // ====================================================
        // TASK POLLING INTERVAL
        // ====================================================

        thread::sleep(
            Duration::from_secs(3)
        );

    }
}
