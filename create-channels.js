import http from 'k6/http';
import { check } from 'k6';

const BASE_URL = 'http://localhost:8080/api/v1';
const TOKEN = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOiI2IiwiZXhwIjoxNzg2NDMwMTkwLCJpYXQiOjE3ODY0MjkyOTB9.tlVo4p8vnUkn3p2QAtczwgyFAqTiQgTq5Wz3sr23kR8";

export const options = {
    scenarios: {
        create_channels: {
            executor: 'shared-iterations',
            vus: 50,
            iterations: 500,
            maxDuration: '1m',
        },
    },
};

export default function () {
    const id = (__VU - 1) * 10 + __ITER + 1;

    const payload = JSON.stringify({
        title: `load-test-${id}`,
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
            `FAILED channel=${id} status=${res.status} body=${res.body}`
        );
    }
}
