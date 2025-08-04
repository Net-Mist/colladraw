import { type Node, type Edge } from './module_bindings';
import { spacetimeState } from './spacetime-service.svelte';


// TODO generate automatically 
export type NodeIO = {
    id: string;
    type: string;
    label: string;
};

export function nodeTypeToInOut(nodeType: string): { inputs: NodeIO[]; outputs: NodeIO[] } {
    if (nodeType === 'flux_kontext') {
        let inputs: NodeIO[] = [
            {
                id: 'input_text',
                type: 'text',
                label: 'Input Text'
            },
            {
                id: 'input_image',
                type: 'image',
                label: 'Input Image'
            }
        ];
        let outputs: NodeIO[] = [
            {
                id: 'output_image',
                type: 'image',
                label: 'Output Image'
            },
        ];
        return { inputs, outputs };
    }
    if (nodeType === 'fake_kontext') {
        let inputs: NodeIO[] = [
            {
                id: 'input_text',
                type: 'text',
                label: 'Input Text'
            },
            {
                id: 'input_image',
                type: 'image',
                label: 'Input Image'
            }
        ];
        let outputs: NodeIO[] = [
            {
                id: 'output_image',
                type: 'image',
                label: 'Output Image'
            },
        ];
        return { inputs, outputs };
    }
    if (nodeType === 'aura_sr') {
        let inputs: NodeIO[] = [
            {
                id: 'input_image',
                type: 'image',
                label: 'Input Image'
            }
        ];
        let outputs: NodeIO[] = [
            {
                id: 'output_image',
                type: 'image',
                label: 'Output Image'
            },
        ];
        return { inputs, outputs };
    }
    if (nodeType === 'hypir') {
        let inputs: NodeIO[] = [
            {
                id: 'input_image',
                type: 'image',
                label: 'Input Image'
            },
            {
                id: 'input_text',
                type: 'text',
                label: 'Input Text'
            }
        ];
        let outputs: NodeIO[] = [
            {
                id: 'output_image',
                type: 'image',
                label: 'Output Image'
            },
        ];
        return { inputs, outputs };
    }
    else {
        return {
            inputs: [],
            outputs: []
        };
    }
}
