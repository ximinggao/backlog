import React from 'react';
import { login } from '../api/login';
import '../Login.css';

interface LoginFormProps {
    setToken: (token: string) => void;
}

export const LoginForm: React.FC<LoginFormProps> = ({ setToken }) => {
    const [email, setEmail] = React.useState('');
    const [password, setPassword] = React.useState('');
    const submitLogin = () => {
        login(email, password).then((token) => {
            setToken(token);
        }).catch((error) => {
            console.error('Login failed:', error);
        });
    };
    const handlePasswordChange = (event: React.ChangeEvent<HTMLInputElement>) => {
        setPassword(event.target.value);
    };
    const handleUsernameChange = (event: React.ChangeEvent<HTMLInputElement>) => {
        setEmail(event.target.value);
    };
    return (
        <div className="login">
            <h1 className="login-title">Login</h1>
            <input
                type="text"
                className="login-input"
                placeholder="Email"
                autoFocus
                onChange={handleUsernameChange}
                value={email}
            />
            <input
                type="password"
                className="login-input"
                placeholder="Password"
                onChange={handlePasswordChange}
                value={password}
            />
            <button className="login-button" id="login-button" onClick={submitLogin}>
                Let's Go
            </button>
        </div>
    );
};
