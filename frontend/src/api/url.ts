export class Url {
    baseUrl: string;
    create: string;
    getAll: string;
    update: string;
    login: string;

    constructor() {
        this.baseUrl = Url.getBaseUrl();
        this.create = `${this.baseUrl}api/v1/to-dos/create`;
        this.getAll = `${this.baseUrl}api/v1/to-dos/get/all`;
        this.update = `${this.baseUrl}api/v1/to-dos/update`;
        this.login = `${this.baseUrl}api/v1/auth/login`;
    }
    
    static getBaseUrl(): string {
        const currentUrl = new URL(window.location.href);
        if (currentUrl.hostname === 'localhost' && currentUrl.port === '3000') {
            return 'http://localhost:8001/';
        }
        return `${currentUrl.origin}/`;
    }

    deleteUrl(name: string): string {
        return `${this.baseUrl}api/v1/to-dos/delete/${name}`;
    }
}
