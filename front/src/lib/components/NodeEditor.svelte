<script lang="ts">
	import {
		SvelteFlow,
		MiniMap,
		Controls,
		Background,
		Panel,
		useSvelteFlow,
		type EdgeTypes,
		type Connection,
		type Edge,
		type OnBeforeConnect
	} from '@xyflow/svelte';

	import { SvelteFlowProvider } from '@xyflow/svelte';
	import '@xyflow/svelte/dist/style.css';
	import PromptNode from '$lib/components/nodes/PromptNode.svelte';
	import ImageNode from '$lib/components/nodes/ImageNode.svelte';

	import DownloadButton from '$lib/components/DownloadButton.svelte';

	import DnDProvider, { useDnD } from '$lib/components/DnDProvider.svelte';
	import SideBar from '$lib/components/SideBar.svelte';
	import VideoGen4 from './nodes/VideoGen4.svelte';
	import GenericProcessing from './nodes/GenericProcessing.svelte';
	import ConnectionLine from '$lib/components/edges/ConnectionLine.svelte';
	import ColoredEdge from './edges/ColoredEdge.svelte';
	import { get_source_dtype, get_dtypes, get_source_color } from '$lib/handle_id';
	import { dataState, spacetimeState } from '$lib/spacetime-service.svelte';
	import { nodeTypeToInOut } from '$lib/processing_nodes';
	import ImageResultNode from './nodes/ImageResultNode.svelte';
	const nodeTypes = {
		prompt: PromptNode,
		image: ImageNode,
		videogen4: VideoGen4,
		flux_kontext: GenericProcessing,
		fake_kontext: GenericProcessing,
		aura_sr: GenericProcessing,
		hypir: GenericProcessing,
		image_result: ImageResultNode
	};

	const edgeTypes: EdgeTypes = {
		colored: ColoredEdge
	};

	let nodes = $derived.by(() => {
		console.log('call nodes computation');
		return dataState.nodes
			.values()
			.map((node) => {
				return {
					id: node.id,
					type: node.nodeType,
					position: { x: node.positionX, y: node.positionY },
					data: {
						type: node.dataType,
						frozen: node.dataFrozen,
						computed: node.dataComputed
					},
					origin: [0.5, 0.0]
				};
			})
			.toArray();
	});

	let edges = $derived.by(() => {
		console.log('call edge computations');
		return dataState.edges
			.values()
			.map((edge) => {
				return {
					id: edge.id,
					source: edge.source,
					target: edge.target,
					sourceHandle: edge.sourceHandle,
					targetHandle: edge.targetHandle,
					style: 'stroke: ' + get_source_color(edge.sourceHandle),
					data: {
						label: edge.dataLabel
					}
				};
			})
			.toArray();
	});

	const type = useDnD();

	const { screenToFlowPosition } = useSvelteFlow();

	const onDragOver = (event: DragEvent) => {
		event.preventDefault();

		if (event.dataTransfer) {
			event.dataTransfer.dropEffect = 'move';
		}
	};

	const onDrop = (event: DragEvent) => {
		event.preventDefault();

		if (!type.current) {
			return;
		}

		const position = screenToFlowPosition({
			x: event.clientX,
			y: event.clientY
		});

		let newNode = {
			id: `${type.current}=${crypto.randomUUID()}`,
			type: type.current,
			position,
			data: {},
			origin: [0.5, 0.0]
		} satisfies Node;
		if (type.current === 'image') {
			newNode.data = {
				type: 'image',
				frozen: false,
				computed: ''
			};
		} else if (type.current === 'prompt') {
			newNode.data = {
				type: 'text',
				frozen: false,
				computed: ''
			};
		} else if (type.current === 'videogen4') {
			newNode.data = {
				type: 'video',
				frozen: false,
				computed: ''
			};
		} else if (type.current === 'flux_kontext') {
			newNode.data = {
				type: 'generic_processing',
				frozen: false,
				computed: '',
			};
		} else if (type.current === 'fake_kontext') {
			newNode.data = {
				type: 'generic_processing',
				frozen: false,
				computed: '',
			};
		} else if (type.current === 'aura_sr') {
			newNode.data = {
				type: 'generic_processing',
				frozen: false,
				computed: '',
			};
		} else if (type.current === 'hypir') {
			newNode.data = {
				type: 'generic_processing',
				frozen: false,
				computed: '',
			};
		} else {
			console.error('Unknown node type:', type.current);
			return;
		}

		// Optimistic update of the nodes state
		nodes = [...nodes, newNode];

		console.log('Creating new node:', newNode);

		// call the spacetimedb reducer to register the node creation
		spacetimeState.dbConnection?.reducers.createNode({
			id: newNode.id,
			boardId: spacetimeState.boardId,
			computationInProgress: false,
			nodeType: newNode.type,
			positionX: newNode.position.x,
			positionY: newNode.position.y,
			dataFrozen: newNode.data.frozen,
			dataComputed: newNode.data.computed,
			dataType: newNode.data.type
		});
	};

	const onBeforeConnect: (connection: Connection) => void | boolean | Edge = (connection) => {
		console.log('onBeforeConnect', connection);

		// get handle ids.
		let sourceHandle: string | null = connection.sourceHandle;
		let targetHandle: string | null = connection.targetHandle;

		if (!sourceHandle || !targetHandle) {
			console.error(
				'Connection must have both source and target handles. Source:',
				sourceHandle,
				'Target:',
				targetHandle
			);
			return false;
		}

		// validation: the source dtype must match one of the target dtype.
		let sourceDType = get_source_dtype(sourceHandle);
		let targetDTypes = get_dtypes(targetHandle);
		if (sourceDType && targetDTypes && !targetDTypes.includes(sourceDType)) {
			console.error(
				`Connection from "${sourceHandle}" to "${targetHandle}" is invalid: source dtype "${sourceDType}" does not match target dtypes "${targetDTypes}"`
			);
			return false;
		}

		// get color from source node.
		let color = get_source_color(sourceHandle);
		if (!color) {
			console.error(`No color found for source handle "${sourceHandle}"`);
			return false;
		}

		// Create the edge with the color.
		let edge = {
			id: `${sourceHandle}|${targetHandle}`,
			source: connection.source,
			target: connection.target,
			sourceHandle: sourceHandle,
			targetHandle: targetHandle,
			style: 'stroke: ' + color,
			data: {
				label: `${sourceHandle} -> ${targetHandle}`
			}
		} satisfies Edge;
		console.log('Creating edge:', edge);

		// the optimisitic update of the edges state is automatic
		spacetimeState.dbConnection?.reducers.createEdge({
			id: edge.id,
			source: edge.source,
			target: edge.target,
			sourceHandle: edge.sourceHandle,
			targetHandle: edge.targetHandle,
			style: edge.style,
			dataLabel: edge.data.label,
			boardId: spacetimeState.boardId
		});
		return edge;
	};

	const onDelete = ({ nodes, edges }) => {
		console.log('onDelete', nodes, edges);
		nodes.forEach((node) => {
			console.log('Deleting node:', node);
			spacetimeState.dbConnection?.reducers.deleteNode(node.id);
		});
	};

	const onNodeDrag = ({ event, node, targetNode }) => {
		console.log('onNodeDrag', event, node, targetNode);
		console.log('onNodeDrag', targetNode.id);
		spacetimeState.dbConnection?.reducers.moveNode(
			targetNode.id,
			targetNode.position.x,
			targetNode.position.y
		);
	};

	const onConnectEnd = ({ event, connectionState }) => {
		console.log('onConnectEnd', event, connectionState);
	};
</script>

<div>
	<SvelteFlow
		bind:nodes
		bind:edges
		{nodeTypes}
		{edgeTypes}
		fitView
		ondragover={onDragOver}
		ondrop={onDrop}
		ondelete={onDelete}
		onnodedragstop={onNodeDrag}
		connectionLineComponent={ConnectionLine}
		onbeforeconnect={onBeforeConnect}
		onconnectend={onConnectEnd}
	>
		<Background />
		<DownloadButton />
		<Controls />
		<MiniMap
			nodeColor={(node) => {
				switch (node.type) {
					case 'input':
						return '#6ede87';
					case 'output':
						return '#6865A5';
					default:
						return '#ff0072';
				}
			}}
			zoomable
			pannable
		/>
	</SvelteFlow>
	<SideBar />
</div>

<style>
	div {
		height: 100vh;
		width: 100vw;
		display: flex;
		flex-direction: column-reverse;
	}
</style>
