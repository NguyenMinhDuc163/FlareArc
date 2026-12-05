import type { Reporter, TestCase, TestResult, FullResult } from '@playwright/test/reporter';
import { mkdirSync, writeFileSync, existsSync } from 'node:fs';

function safe(value: string) {
  return value.replace(/https?:\/\/[^\s)]+/g, '[URL]').replace(/\b[0-9a-f]{32,}\b/gi, '[ID]')
    .replace(/((?:token|secret|authorization|cookie|password|signature)[\w-]*\s*[:=]\s*)[^\s,;]+/gi, '$1[REDACTED]')
    .replace(/\|/g, '\\|').replace(/[\r\n]+/g, ' ').slice(0, 500);
}

export default class MarkdownReport implements Reporter {
  rows: { title: string; status: string; note: string; resources: string[]; coverage: string[] }[] = [];
  started = new Date();
  builds = new Set<string>();
  onTestEnd(test: TestCase, result: TestResult) {
    for (const a of test.annotations) if (a.type === 'build' && a.description) this.builds.add(safe(a.description));
    const status = result.status === 'passed' ? 'PASS' : result.status === 'skipped' ? 'BLOCKED' : 'FAIL';
    const reason = test.annotations.filter(a => a.type === 'skip').map(a => a.description).filter(Boolean).join('; ');
    this.rows.push({ title: safe(test.titlePath().slice(2).join(' › ')), status,
      resources: test.annotations.filter(a => a.type === 'resource').map(a => safe(a.description || '')),
      coverage: test.annotations.filter(a => a.type === 'coverage').map(a => safe(a.description || '')),
      note: safe((status === 'PASS' ? 'Assertions của ca test đã đạt.' : reason || result.error?.message || result.status) + test.annotations.filter(a => a.type === 'resource' || a.type === 'coverage').map(a => ' ' + a.description).join('')) });
  }
  onEnd(result: FullResult) {
    const total = (status: string) => this.rows.filter(r => r.status === status).length;
    const url = process.env.E2E_BASE_URL;
    const target = url ? new URL(url).origin : 'Chưa cấu hình';
    const date = this.started.toLocaleString('sv-SE', { timeZone: 'Asia/Ho_Chi_Minh' });
    const lines = [
      '# Báo cáo E2E FlareArc', '',
      `Thời điểm: ${date} (Asia/Ho_Chi_Minh). Target: ${target}. Browser: Chromium.`, '',
      `Kết quả runner: **${result.status}**. PASS: **${total('PASS')}** · FAIL: **${total('FAIL')}** · BLOCKED: **${total('BLOCKED')}**.`, '',
      `Version UI quan sát được: **${[...this.builds].join(', ') || 'chưa quan sát được trong nhóm chạy này'}**.`, '',
      `Đánh giá phạm vi chạy: **${total('FAIL') ? 'CÓ CA THẤT BẠI, cần review' : total('BLOCKED') ? 'CHƯA ĐỦ ĐIỀU KIỆN kết luận toàn bộ chức năng' : 'Các ca trong phạm vi chạy đã đạt'}**.`, '',
      'Không sửa lỗi ứng dụng, không build và không thay đổi CI/CD trong lần kiểm tra này.', '',
      `Mutation: **${process.env.E2E_ALLOW_MUTATIONS === 'true' ? 'được bật theo cấu hình chạy' : 'tắt'}**. Auth state local: **${existsSync(process.env.E2E_AUTH_STATE || 'playwright/.auth/user.json') ? 'có file; không chứng minh session còn hạn' : 'chưa có'}**.`, '',
      '## Kết quả từng ca', '', '| Ca kiểm tra | Kết quả | Ghi nhận |', '| --- | --- | --- |',
      ...this.rows.map(r => `| ${r.title} | ${r.status} | ${r.note} |`), '',
      '## Giới hạn đánh giá', '',
      '- PASS màn hình/form/tab chỉ xác nhận đúng phạm vi đó; không chứng nhận CRUD/deployment/delivery/remote connection của cả module.',
      '- BLOCKED chưa được kiểm tra, không tính là PASS. Quyền Cloudflare/setup cần xác minh riêng với grant hiện tại.',
      '- Bộ test không tự build hoặc khởi động ứng dụng. Image đang deploy có thể khác source checkout.',
      '- Các ca cần xác minh ngoài browser và phạm vi chưa tự động hóa được liệt kê trong [ma trận kịch bản](../../e2e/README.md).',
      '- Trace, screenshot, HTML report và auth state chỉ lưu local trong thư mục đã gitignore; có thể chứa dữ liệu nhạy cảm. Report Markdown lược thông tin lỗi, dùng artifact local để điều tra.', '',
      '## Xử lý tiếp', '',
      total('FAIL') ? 'Review các ca FAIL và artifact tương ứng trước khi quyết định sửa. Chưa áp dụng bản sửa nào.' : 'Chưa ghi nhận FAIL trong các ca thực sự đã chạy; không suy ra các ca BLOCKED hoạt động đúng.',
      '', 'Hoàn tất điều kiện của các ca BLOCKED rồi chạy lại theo module. Không tăng phạm vi mutation trên production chỉ để làm báo cáo xanh.', '',
    ];
    mkdirSync('docs/reports', { recursive: true });
    writeFileSync('docs/reports/E2E-REPORT.md', lines.join('\n'));
    mkdirSync('docs/reports/runs', { recursive: true });
    writeFileSync(`docs/reports/runs/${this.started.toISOString().replace(/[:.]/g, '-')}.json`, JSON.stringify({ started: this.started.toISOString(), target, status: result.status, rows: this.rows }, null, 2));
  }
}
