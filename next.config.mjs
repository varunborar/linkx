/** @type {import('next').NextConfig} */
const nextConfig = {
  output: 'export',              // writes static site to ./out
  images: { unoptimized: true }, // avoids Image Optimization server
};
export default nextConfig;

