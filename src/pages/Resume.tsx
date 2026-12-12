import { useState } from 'react';
import { DownloadIcon, PrintIcon } from '../components/Icons';
import { about, hasValue } from '../data/content';
import { resolveUrl } from '../utils/resolveUrl';
import './PageCommon.css';
import './Resume.css';

const ResumeComponent: React.FC = () => {
  const [resumeMode, setResumeMode] = useState<'short' | 'comprehensive'>('short');

  // The toggle only appears when a second, comprehensive PDF is configured.
  const hasComprehensive = hasValue(about.comprehensiveResumeUrl);
  const isComprehensive = hasComprehensive && resumeMode === 'comprehensive';
  const resumeUrl = resolveUrl(isComprehensive ? about.comprehensiveResumeUrl : about.resumeUrl);
  const resumeLabel = isComprehensive ? 'Download comprehensive resume' : 'Download resume (PDF)';

  return (
    <div className="page">
      <title>{`Resume · ${about.name}`}</title>
      <header className="page-header">
        <h1 className="page-title">Resume</h1>
        <p className="page-subtitle">Skills, education and a downloadable PDF. This page also prints as a one-page CV.</p>
      </header>

      <div className="resume-section">
        <div className="resume-download-card no-print">
          <div className="resume-icon" aria-hidden="true">📄</div>
          <div>
            <h2>Download resume</h2>
            <p>
              {hasComprehensive
                ? 'Start with the short resume, or switch to the comprehensive PDF when needed.'
                : 'The latest version of my resume as a PDF.'}
            </p>
            <div className="resume-download-actions">
              {hasComprehensive && (
                <div className="resume-toggle-group" role="group" aria-label="Resume format">
                  <button
                    type="button"
                    className={`resume-toggle-button ${!isComprehensive ? 'active' : ''}`}
                    aria-pressed={!isComprehensive}
                    onClick={() => setResumeMode('short')}
                  >
                    Short
                  </button>
                  <button
                    type="button"
                    className={`resume-toggle-button ${isComprehensive ? 'active' : ''}`}
                    aria-pressed={isComprehensive}
                    onClick={() => setResumeMode('comprehensive')}
                  >
                    Comprehensive
                  </button>
                </div>
              )}
              <div className="resume-buttons">
                {hasValue(about.resumeUrl) && (
                  <a href={resumeUrl} className="btn-primary" download>
                    <DownloadIcon size={17} /> {resumeLabel}
                  </a>
                )}
                <button type="button" className="btn-secondary" onClick={() => window.print()}>
                  <PrintIcon size={17} /> Print / Save as PDF
                </button>
              </div>
            </div>
          </div>
        </div>

        <div className="resume-preview">
          <h2 className="resume-section-heading">Skills</h2>
          <div className="skills-grid">
            {[
              { category: 'Languages', items: ['C', 'C++', 'CUDA', 'Python', 'Bash', 'Scala', 'Java', 'MATLAB', 'SystemVerilog'] },
              { category: 'Frameworks', items: ['ROS2', 'PyTorch', 'TensorFlow', 'Keras', 'TensorRT', 'OpenCV', 'OpenCL'] },
              { category: 'Tools', items: ['NVIDIA Jetson', 'Isaac Sim/Gym', 'RViz', 'Docker', 'Git', 'Linux', 'GDB', 'Vitis HLS'] },
              { category: 'Embedded / Robotics', items: ['LiDAR', 'Depth Camera', 'IMU', 'Radar', 'MPC', 'SLAM', 'Localization', 'RTOS', 'Xilinx FPGA'] },
              { category: 'Concepts', items: ['Deep Neural Networks', 'Image Processing', 'Physics Simulation', 'Thread/Process/Memory Sync', 'Optimization', 'Cloud (Azure, AWS, Docker)'] },
            ].map((group) => (
              <div key={group.category} className="skill-group">
                <h3>{group.category}</h3>
                <div className="tag-list">
                  {group.items.map((item) => (
                    <span key={item} className="tag">{item}</span>
                  ))}
                </div>
              </div>
            ))}
          </div>

          <h2 className="resume-section-heading">Education</h2>
          <div className="card">
            <div className="card-body">
              <div className="card-header-row">
                <div>
                  <h3 className="card-title">Master of Science — Electrical Engineering (SEAS)</h3>
                  <p className="edu-institution">University of Pennsylvania, Philadelphia, PA, USA</p>
                </div>
                <span className="card-year">2024 – Jun 2026</span>
              </div>
              <p className="card-desc">GPA: 3.49 / 4.0 · Focus: Robotics, Autonomous Systems, Machine Learning, Deep Neural Networks, Quantum Algorithms, FPGA & Embedded Systems.</p>
            </div>
          </div>
          <div className="card edu-card">
            <div className="card-body">
              <div className="card-header-row">
                <div>
                  <h3 className="card-title">Bachelor of Technology — Electronics &amp; Communications Engineering</h3>
                  <p className="edu-institution">Kurukshetra University, Kurukshetra, India</p>
                </div>
                <span className="card-year">Jun 2019</span>
              </div>
              <p className="card-desc">GPA: 4.0 / 4.0</p>
            </div>
          </div>

          <h2 className="resume-section-heading">Certifications &amp; Resources</h2>
          <div className="resources-list">
            {[
              { name: 'Effective Scala — EPFL (Coursera)', url: 'https://github.com/navjotschahal/scala-json-coder' },
              { name: 'Cracking the Coding Interview — Scala Solutions', url: 'https://github.com/navjotschahal/CtCI-6th-Edition-Scala' },
              { name: 'MEAN Stack — Udemy (Maximilian Schwarzmüller)', url: 'https://github.com/navjotschahal/Posts-Proj-angular-MEAN-practice' },
            ].map((r) => (
              <a key={r.name} href={r.url} target="_blank" rel="noopener noreferrer" className="resource-item">
                📎 {r.name}
              </a>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}


export default ResumeComponent;
