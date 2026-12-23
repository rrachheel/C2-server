use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
};

use serde::{Deserialize, Serialize};

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};


// ============================================================
// CLIENT INFORMATION
// ============================================================

#[derive(Clone, Serialize)]
struct ClientInfo {
    id: String,
    last_seen: u64,
    last_result: String,
}


// ============================================================
// TASK
// ============================================================

#[derive(Clone, Serialize, Deserialize)]
struct Task {
    kind: String,
    message: String,
}


// ============================================================
// HEARTBEAT
// ============================================================

#[derive(Deserialize)]
struct Heartbeat {
    client_id: String,
}


// ============================================================
// EXISTING TASK REQUEST
// ============================================================

#[derive(Deserialize)]
struct TaskRequest {
    client_id: String,
    kind: String,
    message: String,
}


// ============================================================
// RESULT FROM CLIENT
// ============================================================

#[derive(Deserialize)]
struct TaskResult {
    client_id: String,
    result: String,
}


// ============================================================
// COMMAND REQUEST
// ============================================================

#[derive(Deserialize)]
struct CommandRequest {
    client_id: String,
    command: String,
}


// ============================================================
// COMMAND HISTORY
// ============================================================

#[derive(Clone, Serialize)]
struct CommandHistory {
    client_id: String,
    command: String,
    result: String,
    timestamp: u64,
}


#[derive(Deserialize)]
struct HistoryRequest {
    client_id: String,
    command: String,
    result: String,
}


// ============================================================
// SERVER STATE
// ============================================================

#[derive(Default)]
struct AppData {

    // All connected clients
    clients: HashMap<String, ClientInfo>,

    // Separate task queue for every client
    tasks: HashMap<String, VecDeque<Task>>,

    // Command history
    history: Vec<CommandHistory>,
}


type AppState = Arc<Mutex<AppData>>;


// ============================================================
// TIMESTAMP
// ============================================================

fn timestamp() -> u64 {

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}


// ============================================================
// DASHBOARD
// ============================================================

async fn dashboard() -> Html<&'static str> {

    Html(
        r#"
<!DOCTYPE html>

<html>

<head>

<meta charset="UTF-8">

<title>Rust VMware Security Lab</title>

<style>

body {
    font-family: Arial, sans-serif;
    background: #f4f6fa;
    margin: 40px;
    color: #222;
}

h1 {
    color: #24364b;
}

section {
    background: white;
    padding: 22px;
    border-radius: 10px;
    margin-bottom: 20px;
}

table {
    width: 100%;
    border-collapse: collapse;
}

th,
td {
    border: 1px solid #ddd;
    padding: 12px;
    text-align: left;
    vertical-align: top;
}

th {
    background: #e8edf4;
}

button {
    padding: 8px 14px;
    margin: 4px;
    cursor: pointer;
}

button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
}

input,
select {
    padding: 9px;
    margin: 4px;
}

input {
    width: 350px;
}

pre {
    background: #111;
    color: #eee;
    padding: 15px;
    border-radius: 6px;
    white-space: pre-wrap;
    word-wrap: break-word;
    min-height: 40px;
}

.online {
    color: green;
    font-weight: bold;
}

.offline {
    color: #a33;
    font-weight: bold;
}

#commandFeedback {
    font-weight: bold;
}

</style>

</head>


<body>


<h1>Rust VMware Security Lab</h1>

<p>
Local server and client communication simulator
</p>


<!-- ========================================================
     CONNECTED CLIENTS
========================================================= -->

<section>

<h2>Connected Clients</h2>

<table>

<thead>

<tr>
    <th>Client ID</th>
    <th>Status</th>
    <th>Last Seen</th>
    <th>Last Result</th>
    <th>History</th>
</tr>

</thead>

<tbody id="clients"></tbody>

</table>

</section>


<!-- ========================================================
     COMMAND CONSOLE
========================================================= -->

<section>

<h2>Command Console</h2>

<p>
Select a client and enter one of the supported commands.
</p>


<label>
Client:
</label>

<select id="clientSelect">

<option value="">
Select client
</option>

</select>


<br>


<label>
Command:
</label>

<input
    id="commandInput"
    placeholder="e.g. hostname"
/>


<button onclick="sendCommand()">
Run
</button>


<h3>Allowed Commands</h3>

<pre>hostname
whoami
ipconfig
systeminfo
get_time
disk_info
echo &lt;text&gt;</pre>


<p id="commandFeedback">
No command submitted.
</p>


<h3>Latest Output</h3>

<pre id="output">No client selected.</pre>

</section>


<!-- ========================================================
     COMMAND HISTORY
========================================================= -->

<section>

<h2>Command History</h2>

<p>
Select a client to view its command history.
</p>


<select id="historyClient">

<option value="">
Select client
</option>

</select>


<button onclick="loadHistory()">
View History
</button>


<table>

<thead>

<tr>
    <th>Time</th>
    <th>Command</th>
    <th>Output</th>
</tr>

</thead>

<tbody id="history"></tbody>

</table>

</section>


<script>


// ============================================================
// REFRESH CLIENTS
// ============================================================

async function refresh() {

    try {

        const response =
            await fetch('/api/clients');

        const clients =
            await response.json();


        const table =
            document.getElementById('clients');

        const clientSelect =
            document.getElementById('clientSelect');

        const historyClient =
            document.getElementById('historyClient');

        const output =
            document.getElementById('output');


        // Remember currently selected client

        const previousClient =
            clientSelect.value;

        const previousHistoryClient =
            historyClient.value;


        // Clear client table

        table.innerHTML = '';


        // Rebuild client dropdown

        clientSelect.innerHTML =
            '<option value="">Select client</option>';


        // Rebuild history dropdown

        historyClient.innerHTML =
            '<option value="">Select client</option>';


        // ====================================================
        // DISPLAY EVERY CLIENT
        // ====================================================

        for (const c of clients) {

            const online =
                Date.now() / 1000
                - c.last_seen < 330;


            // ------------------------------------------------
            // TABLE ROW
            // ------------------------------------------------

            const row =
                document.createElement('tr');


            const idCell =
                document.createElement('td');

            idCell.textContent =
                c.id;


            const statusCell =
                document.createElement('td');

            statusCell.textContent =
                online
                    ? 'Online'
                    : 'Offline';

            statusCell.className =
                online
                    ? 'online'
                    : 'offline';


            const timeCell =
                document.createElement('td');

            timeCell.textContent =
                new Date(
                    c.last_seen * 1000
                ).toLocaleString();


            const resultCell =
                document.createElement('td');

            resultCell.textContent =
                c.last_result;


            // ------------------------------------------------
            // HISTORY BUTTON
            // ------------------------------------------------

            const historyCell =
                document.createElement('td');


            const historyButton =
                document.createElement('button');

            historyButton.textContent =
                'View History';


            historyButton.onclick =
                function () {

                    historyClient.value =
                        c.id;

                    loadHistory();

                };


            historyCell.appendChild(
                historyButton
            );


            // ------------------------------------------------
            // ADD CELLS
            // ------------------------------------------------

            row.appendChild(idCell);
            row.appendChild(statusCell);
            row.appendChild(timeCell);
            row.appendChild(resultCell);
            row.appendChild(historyCell);


            table.appendChild(row);


            // ------------------------------------------------
            // CLIENT DROPDOWN
            // ------------------------------------------------

            const option =
                document.createElement('option');

            option.value =
                c.id;

            option.textContent =
                c.id;

            clientSelect.appendChild(
                option
            );


            // ------------------------------------------------
            // HISTORY DROPDOWN
            // ------------------------------------------------

            const historyOption =
                document.createElement('option');

            historyOption.value =
                c.id;

            historyOption.textContent =
                c.id;

            historyClient.appendChild(
                historyOption
            );


            // ------------------------------------------------
            // UPDATE LATEST OUTPUT
            // ------------------------------------------------

            if (c.id === previousClient) {

                output.textContent =
                    c.last_result;

            }

        }


        // ====================================================
        // RESTORE CLIENT SELECTION
        // ====================================================

        if (
            [...clientSelect.options]
                .some(
                    option =>
                        option.value === previousClient
                )
        ) {

            clientSelect.value =
                previousClient;

        }


        // ====================================================
        // RESTORE HISTORY SELECTION
        // ====================================================

        if (
            [...historyClient.options]
                .some(
                    option =>
                        option.value === previousHistoryClient
                )
        ) {

            historyClient.value =
                previousHistoryClient;

        }

    }

    catch (error) {

        console.log(
            'Refresh error:',
            error
        );

    }

}


// ============================================================
// SELECT CLIENT → SHOW LATEST OUTPUT
// ============================================================

document
    .getElementById('clientSelect')
    .addEventListener(
        'change',
        async function () {

            const clientId =
                this.value;


            const output =
                document.getElementById(
                    'output'
                );


            if (!clientId) {

                output.textContent =
                    'No client selected.';

                return;

            }


            try {

                const response =
                    await fetch(
                        '/api/clients'
                    );


                const clients =
                    await response.json();


                const client =
                    clients.find(
                        c =>
                            c.id === clientId
                    );


                if (client) {

                    output.textContent =
                        client.last_result;

                }

                else {

                    output.textContent =
                        'Client not found.';

                }

            }

            catch (error) {

                output.textContent =
                    'Error loading output: '
                    + error;

            }

        }
    );


// ============================================================
// SEND COMMAND
// ============================================================

async function sendCommand() {

    const clientId =
        document.getElementById(
            'clientSelect'
        ).value;


    const command =
        document.getElementById(
            'commandInput'
        ).value.trim();


    const feedback =
        document.getElementById(
            'commandFeedback'
        );


    const output =
        document.getElementById(
            'output'
        );


    // --------------------------------------------------------
    // VALIDATION
    // --------------------------------------------------------

    if (!clientId) {

        feedback.textContent =
            'Please select a client.';

        return;

    }


    if (!command) {

        feedback.textContent =
            'Please enter a command.';

        return;

    }


    // --------------------------------------------------------
    // SEND TO SERVER
    // --------------------------------------------------------

    try {

        const response =
            await fetch(
                '/api/command',
                {

                    method: 'POST',

                    headers: {
                        'Content-Type':
                            'application/json'
                    },

                    body:
                        JSON.stringify({

                            client_id:
                                clientId,

                            command:
                                command

                        })

                }
            );


        if (response.ok) {

            feedback.textContent =
                'Command queued for '
                + clientId
                + '. Waiting for result...';


            output.textContent =
                'Waiting for '
                + clientId
                + '...';


            document.getElementById(
                'commandInput'
            ).value = '';

        }

        else {

            feedback.textContent =
                'Command rejected. '
                + 'Use one of the allowed commands.';

        }

    }

    catch (error) {

        feedback.textContent =
            'Request error: '
            + error;

    }

}


// ============================================================
// LOAD HISTORY
// ============================================================

async function loadHistory() {

    const clientId =
        document.getElementById(
            'historyClient'
        ).value;


    const table =
        document.getElementById(
            'history'
        );


    if (!clientId) {

        table.innerHTML = '';

        return;

    }


    try {

        const response =
            await fetch(
                '/api/history/'
                + encodeURIComponent(clientId)
            );


        const history =
            await response.json();


        table.innerHTML = '';


        // ====================================================
        // DISPLAY HISTORY
        // ====================================================

        for (const item of history) {

            const row =
                document.createElement('tr');


            const time =
                document.createElement('td');

            time.textContent =
                new Date(
                    item.timestamp * 1000
                ).toLocaleString();


            const command =
                document.createElement('td');

            command.textContent =
                item.command;


            const result =
                document.createElement('td');

            result.textContent =
                item.result;


            row.appendChild(time);

            row.appendChild(command);

            row.appendChild(result);


            table.appendChild(row);

        }

    }

    catch (error) {

        console.log(
            'History error:',
            error
        );

    }

}


// ============================================================
// AUTO REFRESH
// ============================================================

refresh();

setInterval(
    refresh,
    3000
);

</script>


</body>

</html>
"#,
    )
}


// ============================================================
// HEARTBEAT
// ============================================================

async fn heartbeat(
    State(state): State<AppState>,
    Json(data): Json<Heartbeat>,
) -> StatusCode {

    if data.client_id.is_empty()
        || data.client_id.len() > 64
    {
        return StatusCode::BAD_REQUEST;
    }


    let mut db =
        state.lock().unwrap();


    // --------------------------------------------------------
    // CREATE CLIENT IF IT DOES NOT EXIST
    // --------------------------------------------------------

    let client =
        db.clients
            .entry(data.client_id.clone())
            .or_insert(
                ClientInfo {

                    id:
                        data.client_id.clone(),

                    last_seen:
                        timestamp(),

                    last_result:
                        "Waiting".to_string(),

                }
            );


    // --------------------------------------------------------
    // UPDATE LAST SEEN
    // --------------------------------------------------------

    client.last_seen =
        timestamp();


    // --------------------------------------------------------
    // MAKE SURE CLIENT HAS A QUEUE
    // --------------------------------------------------------

    db.tasks
        .entry(data.client_id)
        .or_insert_with(VecDeque::new);


    StatusCode::OK
}


// ============================================================
// GET CLIENTS
// ============================================================

async fn clients(
    State(state): State<AppState>,
) -> Json<Vec<ClientInfo>> {

    let db =
        state.lock().unwrap();


    Json(
        db.clients
            .values()
            .cloned()
            .collect()
    )
}


// ============================================================
// QUEUE EXISTING TEST TASK
// ============================================================

async fn queue_task(
    State(state): State<AppState>,
    Json(req): Json<TaskRequest>,
) -> StatusCode {

    if ![
        "PING",
        "ECHO",
        "HEARTBEAT",
    ]
    .contains(&req.kind.as_str())
        || req.message.len() > 256
    {
        return StatusCode::BAD_REQUEST;
    }


    let mut db =
        state.lock().unwrap();


    if !db.clients.contains_key(
        &req.client_id
    ) {
        return StatusCode::NOT_FOUND;
    }


    db.tasks
        .entry(req.client_id)
        .or_insert_with(VecDeque::new)
        .push_back(
            Task {

                kind:
                    req.kind,

                message:
                    req.message,

            }
        );


    StatusCode::OK
}


// ============================================================
// QUEUE SAFE COMMAND
// ============================================================

async fn queue_command(
    State(state): State<AppState>,
    Json(req): Json<CommandRequest>,
) -> StatusCode {

    let command =
        req.command.trim();


    // --------------------------------------------------------
    // SAFE ALLOWLIST
    // --------------------------------------------------------

    let allowed =
        command == "hostname"
        || command == "whoami"
        || command == "ipconfig"
        || command == "systeminfo"
        || command == "get_time"
        || command == "disk_info"
        || command.starts_with("echo ");


    if !allowed {

        return StatusCode::BAD_REQUEST;

    }


    if command.len() > 256 {

        return StatusCode::BAD_REQUEST;

    }


    let mut db =
        state.lock().unwrap();


    if !db.clients.contains_key(
        &req.client_id
    ) {

        return StatusCode::NOT_FOUND;

    }


    // --------------------------------------------------------
    // ADD TO THAT CLIENT'S QUEUE
    // --------------------------------------------------------

    db.tasks
        .entry(req.client_id)
        .or_insert_with(VecDeque::new)
        .push_back(
            Task {

                kind:
                    "COMMAND".to_string(),

                message:
                    command.to_string(),

            }
        );


    StatusCode::OK
}


// ============================================================
// CLIENT GETS NEXT TASK
// ============================================================

async fn get_task(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Json<Option<Task>> {

    let mut db =
        state.lock().unwrap();


    let task =
        db.tasks
            .get_mut(&id)
            .and_then(|queue|
                queue.pop_front()
            );


    Json(task)
}


// ============================================================
// CLIENT SUBMITS RESULT
// ============================================================

async fn submit_result(
    State(state): State<AppState>,
    Json(data): Json<TaskResult>,
) -> StatusCode {

    if data.result.len() > 4096 {

        return StatusCode::BAD_REQUEST;

    }


    let mut db =
        state.lock().unwrap();


    match db.clients.get_mut(
        &data.client_id
    ) {

        Some(client) => {

            // ------------------------------------------------
            // UPDATE LATEST RESULT
            // ------------------------------------------------

            client.last_result =
                data.result;

            client.last_seen =
                timestamp();


            StatusCode::OK

        }


        None => {

            StatusCode::NOT_FOUND

        }

    }
}


// ============================================================
// SAVE COMMAND HISTORY
// ============================================================

async fn save_history(
    State(state): State<AppState>,
    Json(data): Json<HistoryRequest>,
) -> StatusCode {

    if data.command.len() > 256
        || data.result.len() > 4096
    {

        return StatusCode::BAD_REQUEST;

    }


    let mut db =
        state.lock().unwrap();


    if !db.clients.contains_key(
        &data.client_id
    ) {

        return StatusCode::NOT_FOUND;

    }


    db.history.push(
        CommandHistory {

            client_id:
                data.client_id,

            command:
                data.command,

            result:
                data.result,

            timestamp:
                timestamp(),

        }
    );


    // --------------------------------------------------------
    // Keep maximum 1000 history entries
    // --------------------------------------------------------

    if db.history.len() > 1000 {

        let excess =
            db.history.len() - 1000;

        db.history
            .drain(0..excess);

    }


    StatusCode::OK
}


// ============================================================
// GET HISTORY FOR ONE CLIENT
// ============================================================

async fn get_history(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> Json<Vec<CommandHistory>> {

    let db =
        state.lock().unwrap();


    let results =
        db.history
            .iter()
            .filter(
                |entry|
                    entry.client_id == id
            )
            .cloned()
            .collect();


    Json(results)
}


// ============================================================
// MAIN
// ============================================================

#[tokio::main]
async fn main() {

    let state: AppState =
        Arc::new(
            Mutex::new(
                AppData::default()
            )
        );


    let app =
        Router::new()

            // Dashboard
            .route(
                "/",
                get(dashboard)
            )

            // Heartbeat
            .route(
                "/api/heartbeat",
                post(heartbeat)
            )

            // Client list
            .route(
                "/api/clients",
                get(clients)
            )

            // Existing test tasks
            .route(
                "/api/queue",
                post(queue_task)
            )

            // Safe command console
            .route(
                "/api/command",
                post(queue_command)
            )

            // Client task polling
            .route(
                "/api/task/:id",
                get(get_task)
            )

            // Client results
            .route(
                "/api/result",
                post(submit_result)
            )

            // History
            .route(
                "/api/history",
                post(save_history)
            )

            .route(
                "/api/history/:id",
                get(get_history)
            )

            .with_state(state);


    // ========================================================
    // SERVER
    // ========================================================

    let listener =
        tokio::net::TcpListener::bind(
            "0.0.0.0:3000"
        )
        .await
        .expect(
            "Could not start server"
        );


    println!(
        "================================"
    );

    println!(
        "Rust VMware Lab Server Started"
    );

    println!(
        "================================"
    );

    println!(
        "Dashboard: http://192.168.244.131:3000"
    );

    println!(
        "Waiting for test clients..."
    );


    axum::serve(
        listener,
        app
    )
    .await
    .unwrap();
}
