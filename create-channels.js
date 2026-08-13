import http from 'k6/http';
import { check } from 'k6';
import exec from 'k6/execution';

const BASE_URL = 'http://localhost:8080/api/v1';
const TOKEN = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI5IiwiZXhwIjoxNzg2NjA0MTM2LCJpYXQiOjE3ODY2MDMyMzZ9.twXXn-q9jtcu8a8DMf6iRzvcfZpgh2gJ5yXSm2zq2eQ";

export const options = {
    scenarios: {
        create_channels: {
            executor: 'shared-iterations',
            vus: 5000, // يُفضل خفض الـ VUs المتزامنة قليلاً لتقليل الإجهاد الصادم على الـ DB
            iterations: 5000,
            maxDuration: '2m',
        },
    },
};

export default function () {
    // رقم تسلسلي فريد يضمن عدم التكرار عالمياً عبر كل الـ VUs
    // يبدأ من 501 وينتهي عند 5000
    const uniqueId = exec.scenario.iterationInTest + 5501;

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
        }
    );

    check(res, {
        'channel created': (r) => r.status >= 200 && r.status < 300,
    });

    if (res.status < 200 || res.status >= 300) {
        console.log(
            `FAILED channel=${uniqueId} status=${res.status} body=${res.body}`
        );
    }
}
