import http from 'k6/http';
import { check } from 'k6';
import exec from 'k6/execution';

const BASE_URL = 'http://localhost:8080/api/v1';
const TOKEN = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOjEsImV4cCI6MTc4NzAwMTg1NiwiaWF0IjoxNzg3MDAwOTU2fQ.L-ZGaX9FTc8BRju7oAHWy1oZniaVTvuwQR1UUVHj5dw";

export const options = {
    scenarios: {
        create_channels: {
            executor: 'constant-arrival-rate',
            rate: 200,             // Target 200 requests/sec
            timeUnit: '1s',        // Per 1 second
            duration: '30s',       // Test length
            preAllocatedVUs: 100,  // Pre-allocated VUs
            maxVUs: 300,           // Cap VUs to prevent OS socket starvation
        },
    },
};

export default function () {
    const uniqueId = exec.scenario.iterationInTest;

    const payload = JSON.stringify({
        title: `test-${uniqueId}`,
        disabled: false,
        user_id: 1,
        required_auth: false,
    });

    const res = http.post(
        `${BASE_URL}/channel`,
        payload,
        {
            headers: {
                'Content-Type': 'application/json',
                'Authorization': `Bearer ${TOKEN}`,
            },
            timeout: '5s', // Fail fast instead of hanging 60s
        }
    );

    check(res, {
        'channel created': (r) => r.status >= 200 && r.status < 300,
    });
}
