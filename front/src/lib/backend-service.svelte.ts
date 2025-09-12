export const backendState = $state({
    connected: false,
    userName: null as string | null,
    userId: null as number | null,
    socket: null as WebSocket | null,
});

export type Node = {
    id: string;
    nodeType: string;
    dataType: string;
    positionX: number;
    positionY: number;
    dataFrozen: boolean;
    dataComputed: string;
    computationInProgress: boolean;
};

export type Edge = {
    id: string;
    source: string;
    target: string;
    sourceHandle: string;
    targetHandle: string;
    dataLabel: string;
};

export type User = {
    id: number;
    name: string;
    online: boolean;
};

export const dataState = $state({
    //   messages: [] as Message[],
    users: new Map<string, User>(),
    nodes: new Map<string, Node>(),
    edges: new Map<string, Edge>()
});

export function setUserName(name: string) {
    backendState.userName = name;
    localStorage.setItem('userName', name);
}

export async function connectToBackend(boardName: string) {
    // TODO: have different behavior for dev and prod
    const backendAddress = window.location.hostname === 'localhost' ?
        `${window.location.hostname}:8001` :
        window.location.origin;

    // first get values from localstorage if they exist
    backendState.userName = localStorage.getItem('userName');
    let userId = localStorage.getItem('userId');
    if (userId != null) {
        backendState.userId = parseInt(userId);
    }

    // If username doesn't exist, abort
    if (!backendState.userName) {
        console.error('No username found');
        return;
    }

    // If username exist, but not user id, query it
    if (!backendState.userId) {
        console.log('Querying user ID');
        const response = await fetch(`http://${backendAddress}/user/login_or_create`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ name: backendState.userName }),
        });

        if (response.ok) {
            const data = await response.json();
            console.log(data)
            backendState.userId = data;
            localStorage.setItem('userId', data);
        } else {
            console.error('Failed to get user ID');
        }
    }

    // init the websocket connection
    console.log("Initializing WebSocket connection for user:", backendState.userId);
    const socket = new WebSocket(`ws://${backendAddress}/websocket`);

    socket.onopen = () => {
        console.log('WebSocket connection established');
        backendState.socket = socket;
        backendState.connected = true;

        // the client need to send the first message
        socket.send(JSON.stringify({
            reducer: 'Connect',
            payload: {
                clientId: backendState.userId,
                boardName: boardName
            }
        }));
    };

    socket.onmessage = (event) => {
        const data = JSON.parse(event.data);
        console.log('Received WebSocket message:', data);
        processBackendMessage(data);
    };

    socket.onclose = () => {
        console.log('WebSocket connection closed');
        backendState.connected = false;
    };
    backendState.socket = socket;
}


export type UpdateType = 'New' | 'Update' | 'Deleted';
export type DataChanged = 'User' | 'Board' | 'Node' | 'Edge';
export type ServerMessage = {
    updateType: UpdateType;
    dataChanged: DataChanged;
    payload: (Node | Edge | User)[];
};
export type ServerMessagesBatch = {
    messages: ServerMessage[];
};

function processBackendMessage(message: ServerMessagesBatch | ServerMessage) {
    // if message is a ServerMessagesBatch, then call recursively the function on all messages
    if ('messages' in message) {
        message.messages.forEach(processBackendMessage);
        return;
    }
    let op = null;
    console.log("process", message)
    switch (message.updateType) {
        case 'New':
            op = (state, message: ServerMessage) => { message.payload.forEach(item => state.set(item.id, item)) };
            break;
        case 'Update':
            op = (state, message: ServerMessage) => message.payload.forEach(item => state.set(item.id, item));
            break;
        case 'Deleted':
            op = (state, message: ServerMessage) => message.payload.forEach(item => state.delete(item));
            break;
        default:
            console.warn('Unknown message updateType:', message.updateType);
            return
    }

    // an allocation is needed to trigger the reactivity...
    switch (message.dataChanged) {
        case 'User':
            {
                let state = new Map(dataState.users);
                op(state, message);
                dataState.users = state;
                break;
            }
        case 'Node':
            {
                let state = new Map(dataState.nodes);
                op(state, message);
                dataState.nodes = state;
                break;
            }
        case 'Edge':
            {
                let state = new Map(dataState.edges);
                op(state, message);
                dataState.edges = state;
                break;
            }
        default:
            console.warn('Unknown message dataChanged:', message.dataChanged);
            return;
    }
}

export function createNewNode(node: Node) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    dataState.nodes = new Map(dataState.nodes).set(node.id, node);

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'CreateNode',
        payload: node
    }));
}

export function createNewEdge(edge: Edge) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    dataState.edges = new Map(dataState.edges).set(edge.id, edge);

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'CreateEdge',
        payload: edge
    }));
}

export function moveNode(nodeId: string, newX: number, newY: number) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    dataState.nodes = new Map(dataState.nodes).set(nodeId, {
        ...dataState.nodes.get(nodeId)!,
        positionX: newX,
        positionY: newY
    });

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'MoveNode',
        payload: {
            id: nodeId,
            positionX: newX,
            positionY: newY
        }
    }));
}

export function deleteNode(nodeId: string) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    let newDataState = new Map(dataState.nodes);
    newDataState.delete(nodeId);
    dataState.nodes = newDataState;

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'DeleteNode',
        payload: {
            id: nodeId
        }
    }));
}

export function freezeNodeData(nodeId: string, value: string) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    dataState.nodes = new Map(dataState.nodes).set(nodeId, {
        ...dataState.nodes.get(nodeId)!,
        dataFrozen: true,
        dataComputed: value,
    });

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'FreezeNodeData',
        payload: {
            id: nodeId,
            value
        }
    }));
}

export function updateNodeValue(nodeId: string, value: string) {
    // optimistic update
    // allocation is still needed to trigger reactive updates...
    dataState.nodes = new Map(dataState.nodes).set(nodeId, {
        ...dataState.nodes.get(nodeId)!,
        dataComputed: value,
    });

    // call the backend
    backendState.socket?.send(JSON.stringify({
        reducer: 'UpdateNodeValue',
        payload: {
            id: nodeId,
            value
        }
    }));
}

export function createNewConnectedNode(
    sourceNodeId: string,
    sourceHandle: string,
    targetHandle: string,
    nodeType: string,
    nodeData: string,
) {
    const uuid = crypto.randomUUID();
    backendState.socket?.send(JSON.stringify({
        reducer: 'CreateNewConnectedNode',
        payload: {
            sourceNodeId,
            sourceHandle,
            targetHandle,
            nodeType,
            nodeData,
            uuid,
        }
    }));
}