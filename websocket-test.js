// import ws from 'k6/ws';
// import { check } from 'k6';
// import { Counter } from 'k6/metrics';

// // مقاييس مخصصة لمتابعة الرسائل المرسلة والمستقبلة
// const sentMessages = new Counter('sent_messages');
// const receivedMessages = new Counter('received_messages');

// export const options = {
//     scenarios: {
//         active_websocket_test: {
//             executor: 'ramping-vus',
//             startVUs: 0,
//             stages: [
//                 { duration: '30s', target: 500 }, // التدرج حتى 500 مستخدم
//                 { duration: '60s', target: 500 }, // الثبات عند 500 لمدة دقيقة
//                 { duration: '10s', target: 0 },   // الإنهاء التدريجي
//             ],
//             gracefulStop: '5s',
//         },
//     },
// };

// export default function () {
//     const channel = `load-test-${__VU}`;
//     const url = `ws://localhost:8080/api/v1/ws/sub/${channel}`;

//     const params = {
//         headers: {
//             Authorization: `Bearer YOUR_TOKEN_HERE`,
//         },
//     };

//     const response = ws.connect(url, params, function (socket) {
//         socket.on('open', function () {
//             // إرسال رسالة كل 5 ثوانٍ من كل مستخدم
//             socket.setInterval(function () {
//                 socket.send(JSON.stringify({ type: 'ping', time: Date.now() }));
//                 sentMessages.add(1);
//             }, 5000);
//         });

//         // عند استقبال رد من السيرفر
//         socket.on('message', function (data) {
//             receivedMessages.add(1);
//         });

//         socket.on('error', function (error) {
//             console.error(`ERROR on ${channel}: ${error.error()}`);
//         });

//         // إغلاق الجلسة بعد 55 ثانية
//         socket.setTimeout(function () {
//             socket.close();
//         }, 55000);
//     });

//     check(response, {
//         'WebSocket connected': (r) => r && r.status === 101,
//     });
// }

import ws from 'k6/ws';
import { check } from 'k6';
import { Counter, Rate } from 'k6/metrics';

const failedConnections = new Counter('failed_connections');
const successRate = new Rate('success_rate');

export const options = {
    scenarios: {
        stress_test: {
            executor: 'ramping-vus',
            startVUs: 100,
            stages: [
                { duration: '30s', target: 500 },  // المرحلة 1: الوصول لـ 500
                { duration: '1m',  target: 1000 }, // المرحلة 2: رفع إلى 1,000
                { duration: '1m',  target: 1500 }, // المرحلة 3: رفع إلى 1,500
                { duration: '1m',  target: 2000 }, // المرحلة 4: رفع إلى 2,000
                { duration: '1m',  target: 3000 }, // المرحلة 5: الذروة 3,000
                { duration: '30s', target: 0 },    // التراجع التدريجي
            ],
            gracefulStop: '10s',
        },
    },
    // إيقاف الاختبار تلقائياً إذا انخفضت نسبة النجاح عن 95%
    thresholds: {
        checks: ['rate>0.95'],
    },
};

export default function () {
    const channel = `stress-${__VU}`;
    const url = `ws://localhost:8080/api/v1/ws/sub/${channel}`;

    const params = {
        headers: {
            Authorization: `Bearer YOUR_TOKEN_HERE`,
        },
    };

    const response = ws.connect(url, params, function (socket) {
        socket.on('open', function () {
            // إرسال بيانات كل 3 ثوانٍ لإبقاء القناة نشطة
            socket.setInterval(function () {
                socket.send(JSON.stringify({ type: 'ping', time: Date.now() }));
            }, 3000);
        });

        socket.on('error', function (error) {
            failedConnections.add(1);
        });

        // إبقاء القناة مفتوحة طوال فترة السيناريو
        socket.setTimeout(function () {
            socket.close();
        }, 180000); // 3 دقائق
    });

    const isConnected = check(response, {
        'WebSocket connected': (r) => r && r.status === 101,
    });

    successRate.add(isConnected);
}
