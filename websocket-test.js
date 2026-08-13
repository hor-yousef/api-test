import ws from 'k6/ws';
import { check, sleep } from 'k6';

export const options = {
    scenarios: {
        shared_channels_test: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: '30s', target: 500 },  // 500 VU
                { duration: '1m',  target: 1000 }, // 1000 VU على نفس القنوات
                { duration: '1m',  target: 2000 }, // 2000 VU
                { duration: '30s', target: 0 },
            ],
            gracefulStop: '5s',
        },
    },
};

export default function () {
    // تدوير المستخدمين على القنوات من 1 إلى 500 فقط لتفادي خطأ 404
    const channelId = ((__VU - 1) % 500) + 1;
    const channel = `load-test-${channelId}`;
    const url = `ws://localhost:8080/api/v1/ws/sub/${channel}`;

    const TOKEN = "YOUR_VALID_TOKEN_HERE";

    const params = {
        headers: {
            Authorization: `Bearer ${TOKEN}`,
        },
    };

    const response = ws.connect(url, params, function (socket) {
        socket.on('open', function () {
            socket.setInterval(function () {
                socket.send(JSON.stringify({ type: 'ping' }));
            }, 5000);
        });

        socket.setTimeout(function () {
            socket.close();
        }, 110000);
    });

    const passed = check(response, {
        'WebSocket connected (101)': (r) => r && r.status === 101,
    });

    if (!passed) {
        if (__ITER < 5) {
            console.log(`[VU ${__VU}] Failed for channel ${channel} with Status: ${response ? response.status : 'No Response'}`);
        }
        sleep(1);
    }
}
