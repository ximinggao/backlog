import axios from 'axios';
import { Url } from './url';

export const login = async (email: string, password: string): Promise<string> => {
    const authToken = btoa(`${email}:${password}`);

    try {
        const response = await axios({
            method: 'get',
            url: new Url().login,
            headers: {
                'Authorization': `Basic ${authToken}`,
                'Content-Type': 'application/json'
            }
        });
        return response.data;
    } catch (error) {
        if (axios.isAxiosError(error)) {
            console.error('Error during login:', error.response?.data || error.message);
        } else {
            console.error('Unexpected error during login:', error);
        }

        alert('Login failed. Please check your credentials and try again.');
        throw error;
    }
}
