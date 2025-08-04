export const BACKEND_URL = 'http://localhost:8001';

export async function upload(file: File): Promise<string> {
    const formData = new FormData();
    formData.append('file', file);

    return fetch(`${BACKEND_URL}/upload`, {
        method: 'POST',
        body: formData,
    })
        .then((response) => {
            if (!response.ok) {
                throw new Error('Failed to upload file');
            }
            return response.json();
        })
        .then((data) => data.url);
}