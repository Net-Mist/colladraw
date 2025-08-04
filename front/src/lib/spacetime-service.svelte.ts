import { Identity } from '@clockworklabs/spacetimedb-sdk';
import { DbConnection, type Message, type User, type Node, type Edge } from './module_bindings';

export const spacetimeState = $state({
  identity: null as Identity | null,
  connected: false,
  dbConnection: null as DbConnection | null,
  user_name: null as string | null,
  boardId: null as string | null, // The current board ID
});


export const dataState = $state({
  messages: [] as Message[],
  users: new Map<string, User>(),

  nodes: new Map<string, Node>(),
  edges: new Map<string, Edge>()
});

/**
 * Manages the messages collection with subscription to SpacetimeDB
 * @param conn SpacetimeDB connection
 */
function setupMessageTracking() {
  if (!spacetimeState.dbConnection) return;

  // Event handlers for message table changes
  const onInsert = (_ctx: any, message: Message) => {
    dataState.messages = [...dataState.messages, message];
    console.log('New message received:', message);
  };

  const onDelete = (_ctx: any, message: Message) => {
    dataState.messages = dataState.messages.filter(
      (m: Message) =>
        m.text !== message.text &&
        m.sent !== message.sent &&
        m.sender !== message.sender
    );
    console.log('Message deleted:', message);
  };

  // Register event handlers
  spacetimeState.dbConnection.db.message.onInsert(onInsert);
  spacetimeState.dbConnection.db.message.onDelete(onDelete);
}

/**
 * Manages the users collection with subscription to SpacetimeDB
 * @param conn SpacetimeDB connection
 */
function setupUserTracking() {
  if (!spacetimeState.dbConnection) return;

  // Event handlers for user table changes
  const onInsert = (_ctx: any, user: User) => {
    dataState.users.set(user.identity.toHexString(), user);
    console.log('New user joined:', user);

    // if new user is ourself, then update the name in the state
    if ((user.identity.isEqual(spacetimeState.identity)) && user.name) {
      spacetimeState.user_name = user.name;
    }
  };

  const onUpdate = (_ctx: any, oldUser: User, newUser: User) => {
    dataState.users.delete(oldUser.identity.toHexString());
    dataState.users.set(newUser.identity.toHexString(), newUser);
    console.log('User updated:', newUser);

    // if updated user is ourself, then update the name in the state
    if ((newUser.identity.isEqual(spacetimeState.identity)) && newUser.name) {
      console.log("match");
      spacetimeState.user_name = newUser.name;
    }
  };

  const onDelete = (_ctx: any, user: User) => {
    dataState.users.delete(user.identity.toHexString());
    console.log('User left:', user);
  };

  // Register event handlers
  spacetimeState.dbConnection.db.user.onInsert(onInsert);
  spacetimeState.dbConnection.db.user.onUpdate(onUpdate);
  spacetimeState.dbConnection.db.user.onDelete(onDelete);
}

function setupNodeTracking() {
  if (!spacetimeState.dbConnection) return;
  const onInsert = (_ctx: any, node: Node) => {
    // an allocation is needed to trigger the reactivity
    dataState.nodes = new Map(dataState.nodes).set(node.id, node);
    console.log('Node inserted:', node);
  };

  const onUpdate = (_ctx: any, oldNode: Node, newNode: Node) => {
    // an allocation is needed to trigger the reactivity
    let n = new Map(dataState.nodes);
    n.delete(oldNode.id);
    n.set(newNode.id, newNode);
    dataState.nodes = n;
    console.log('Node updated:', newNode);
  };

  const onDelete = (_ctx: any, node: Node) => {
    // an allocation is needed to trigger the reactivity
    let n = new Map(dataState.nodes);
    n.delete(node.id);
    dataState.nodes = n;
    console.log('Node deleted:', node);
  };

  spacetimeState.dbConnection.db.node.onInsert(onInsert);
  spacetimeState.dbConnection.db.node.onUpdate(onUpdate);
  spacetimeState.dbConnection.db.node.onDelete(onDelete);

}


function setupEdgeTracking() {
  if (!spacetimeState.dbConnection) return;
  const onInsert = (_ctx: any, edge: Edge) => {
    // an allocation is needed to trigger the reactivity
    dataState.edges = new Map(dataState.edges).set(edge.id, edge);
    console.log('Edge inserted:', edge);
  };

  const onUpdate = (_ctx: any, oldEdge: Edge, newEdge: Edge) => {
    // an allocation is needed to trigger the reactivity
    let e = new Map(dataState.edges);
    e.delete(oldEdge.id);
    e.set(newEdge.id, newEdge);
    dataState.edges = e;
    console.log('Edge updated:', newEdge);
  };

  const onDelete = (_ctx: any, edge: Edge) => {
    // an allocation is needed to trigger the reactivity
    let e = new Map(dataState.edges);
    e.delete(edge.id);
    dataState.edges = e;
    console.log('Edge deleted:', edge);
  };

  spacetimeState.dbConnection.db.edge.onInsert(onInsert);
  spacetimeState.dbConnection.db.edge.onUpdate(onUpdate);
  spacetimeState.dbConnection.db.edge.onDelete(onDelete);

}


/**
 * Connect to SpacetimeDB.
 * Note that a new connection is open every time the user switch board.
 * This simplify the logic of subscribing to the correct queries
 */
export async function connectToSpacetime(board_name: string) {
  console.log('Initializing SpacetimeDB client...');

  // TODO this logic is probably wrong as soon as we have a Traefik between the host and the server
  const moduleAddress = window.location.hostname === 'localhost' ?
    `ws://${window.location.hostname}:3000` :
    window.location.origin;

  const subscribeToQueries = (queries: string[]) => {
    spacetimeState.dbConnection
      ?.subscriptionBuilder()
      .onApplied(() => {
        console.log('SDK client cache initialized.');
      })
      .subscribe(queries);
  };

  const onConnect = (
    conn: DbConnection,
    identity: Identity,
    token: string
  ) => {
    // Update global state
    spacetimeState.identity = identity;
    spacetimeState.connected = true;
    spacetimeState.dbConnection = conn;
    spacetimeState.boardId = board_name;
    localStorage.setItem('auth_token', token);
    console.log(
      'Connected to SpacetimeDB with identity:',
      identity.toHexString()
    );

    // TODO this has nothing to do here
    spacetimeState.dbConnection.reducers.onSendMessage(() => {
      console.log('Message sent.');
    });

    subscribeToQueries(['SELECT * FROM message', 'SELECT * FROM user', "SELECT * FROM node WHERE board_id = '" + board_name + "'", "SELECT * FROM edge WHERE board_id = '" + board_name + "'"]);
    setupMessageTracking();
    setupUserTracking();
    setupNodeTracking();
    setupEdgeTracking();
  };

  const onDisconnect = () => {
    console.log('Disconnected from SpacetimeDB');
    // Update global state
    spacetimeState.identity = null;
    spacetimeState.connected = false;
    spacetimeState.dbConnection = null;
  };

  const onConnectError = (_ctx: any, err: Error) => {
    console.log('Error connecting to SpacetimeDB:', err);
  };

  // Create and store connection
  const connection = DbConnection.builder()
    .withUri(moduleAddress)
    .withModuleName('quickstart-chat') // TODO change
    .withToken(localStorage.getItem('auth_token') || '')
    .onConnect(onConnect)
    .onDisconnect(onDisconnect)
    .onConnectError(onConnectError)
    .build();

  spacetimeState.dbConnection = connection;
}
