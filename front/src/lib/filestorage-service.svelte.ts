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
            // the client return just a string
            return response.text();
        })
        .then((data) => {
            console.log(data);
            return BACKEND_URL + "/files/" + data
        });
}